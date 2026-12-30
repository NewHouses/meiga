//! The framebuffer in a DIB section, and its presentation in a window with
//! GDI.

use std::ptr::{self, NonNull};
use std::slice;

use meiga_core::color::Rgb;
use meiga_core::geometry::{Rect, Size};
use windows_sys::Win32::Foundation::{COLORREF, HWND, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleDC, CreateDIBSection,
    CreateSolidBrush, DIB_RGB_COLORS, DeleteDC, DeleteObject, FillRect, GdiFlush, GetDC,
    GetUpdateRect, HBITMAP, HDC, HGDIOBJ, ReleaseDC, SRCCOPY, SelectObject,
};
use windows_sys::Win32::UI::WindowsAndMessaging::ScrollDC;

use crate::Error;
use crate::canvas::Canvas;

/// How the framebuffer adapts to a new size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    /// Exactly the size, so that it uses no more memory than it needs.
    Exact,
    /// Keep the memory if the size fits in it and, if not, grow with room to
    /// spare: a quarter more in each direction. For when the user resizes the
    /// window with the mouse, so that the memory is not allocated again at
    /// every step.
    Room,
}

/// The most pieces that the rows of a [`Surface`] can be in, each one with rows
/// that are together in the memory: a rectangle takes a copy for each one that
/// it covers. DWM knows what up to 16 copies of a frame change, and with more
/// it draws again the box of all of them, which can be the whole window (ADR
/// 0060). Two parts of the screen that scroll, one above the other, take 7:
/// each one two, and what is above, between and below them.
const MAX_PIECES: usize = 7;

/// The framebuffer: pixels in memory, which are drawn with a [`Canvas`] and
/// copied to a window with GDI.
///
/// The pixels are a DIB section (a device-independent bitmap whose memory the
/// process can write directly), selected in a memory device context, from
/// which `BitBlt` copies them to the window.
///
/// When the text scrolls, its rows move without moving their pixels, which
/// would cost more than half as much as drawing them again: a table says which
/// row of the memory each row of pixels is in ([`Surface::move_rows`]), and
/// the canvas and the copies follow it (subphase 9.2).
pub struct Surface {
    dib: Dib,
    size: Size,
    /// The row of the memory where each row of pixels is, or nothing while
    /// all of them are in their order.
    rows: Vec<u32>,
}

impl Surface {
    pub fn new(size: Size) -> Result<Self, Error> {
        Ok(Self {
            dib: Dib::new(size)?,
            size,
            rows: Vec::new(),
        })
    }

    /// The size in use, which is the size of the window.
    pub const fn size(&self) -> Size {
        self.size
    }

    /// The size of the memory, at least as big as [`Surface::size`].
    pub const fn capacity(&self) -> Size {
        self.dib.capacity
    }

    /// Changes the size in use.
    ///
    /// Returns `true` if the pixels are lost, because the memory was
    /// allocated again, or because rows that had moved go back to their
    /// order in another size: then everything must be drawn again.
    pub fn resize(&mut self, size: Size, fit: Fit) -> Result<bool, Error> {
        let capacity = self.dib.capacity;
        let fits = size.width <= capacity.width && size.height <= capacity.height;
        let target = match fit {
            Fit::Exact if capacity == Dib::capacity_for(size) => None,
            Fit::Exact => Some(size),
            Fit::Room if fits => None,
            Fit::Room => Some(Size::new(
                with_room(size.width).max(capacity.width),
                with_room(size.height).max(capacity.height),
            )),
        };
        if let Some(target) = target {
            self.dib = Dib::new(target)?;
        }
        let moved = !self.rows.is_empty() && size != self.size;
        if target.is_some() || moved {
            self.rows.clear();
        }
        self.size = size;
        Ok(target.is_some() || moved)
    }

    /// Moves rows of text, of `height` rows of pixels each, one after the
    /// other from the row of pixels `top`: each one takes the pixels that
    /// the row `origin` of it had, and the ones without an origin, the ones
    /// of the rows that no other took, on which they must be drawn. The
    /// whole rows of pixels move, also what is on the sides of the text.
    ///
    /// Returns `false` if the rows do not fit in the size in use, or two of
    /// them have the same origin, or they would be in too many pieces in the
    /// memory ([`MAX_PIECES`]): then everything must be drawn again, in order
    /// ([`Surface::straighten`]).
    pub fn move_rows(&mut self, top: u32, height: u32, origin: &[Option<u16>]) -> bool {
        let count = origin.len();
        let (top, height) = (top as usize, height as usize);
        let end = count
            .checked_mul(height)
            .and_then(|pixels| pixels.checked_add(top));
        if height == 0 || end.is_none_or(|end| end > self.size.height as usize) {
            return false;
        }
        let mut taken = vec![false; count];
        for &from in origin.iter().flatten() {
            match taken.get_mut(usize::from(from)) {
                Some(taken) if !*taken => *taken = true,
                _ => return false,
            }
        }
        if self.rows.is_empty() {
            self.rows.extend(0..self.size.height);
        }
        // Each row without an origin takes the pixels of the row that was
        // below the one whose pixels the row above it takes, if no other
        // does: a new row among the ones that move goes with them, as the
        // current line of an editor, so that they stay in few pieces.
        let mut from: Vec<_> = origin.iter().map(|from| from.map(usize::from)).collect();
        for row in 1..count {
            if from[row].is_none()
                && let Some(below) = from[row - 1].map(|above| above + 1)
                && taken.get(below) == Some(&false)
            {
                taken[below] = true;
                from[row] = Some(below);
            }
        }
        // The others take the rows that are left, which are as many as them.
        let mut free = (0..count).filter(|&row| !taken[row]);
        let before = self.rows[top..top + count * height].to_vec();
        for (rows, from) in self.rows[top..].chunks_exact_mut(height).zip(from) {
            if let Some(from) = from.or_else(|| free.next()) {
                rows.copy_from_slice(&before[from * height..][..height]);
            }
        }
        let breaks = self.rows.windows(2).filter(|two| two[0] + 1 != two[1]);
        breaks.count() < MAX_PIECES
    }

    /// Puts the rows that [`Surface::move_rows`] moved back in their order,
    /// in which copying them takes fewer calls: for when everything is drawn
    /// again, because the pixels stay where they are.
    pub fn straighten(&mut self) {
        self.rows.clear();
    }

    /// The pixels in use, to draw on them.
    pub fn canvas(&mut self) -> Canvas<'_> {
        let stride = self.dib.capacity.width as usize;
        let len = stride * self.dib.capacity.height as usize;
        // SAFETY: `bits` points to the `len` pixels of the DIB section, which
        // are aligned and valid while `self.dib` exists. `&mut self` keeps
        // any other Rust code from using them while the canvas lives, and GDI
        // does not use them either: the only GDI calls that read them (the
        // copies in `copy`) are finished with GdiFlush before it returns.
        let pixels = unsafe { slice::from_raw_parts_mut(self.dib.bits.as_ptr(), len) };
        // The size in use always fits in the memory, and so do the rows,
        // which are the ones of the size in use in another order.
        let canvas = Canvas::new(pixels, self.size, stride);
        let canvas = match self.rows.as_slice() {
            [] => canvas,
            rows => canvas.and_then(|canvas| canvas.with_rows(rows)),
        };
        match canvas {
            Some(canvas) => canvas,
            None => Canvas::empty(),
        }
    }

    /// Copies `rects` of the framebuffer to the same place in the window of
    /// `target`.
    pub fn present(&self, target: &WindowDc, rects: &[Rect]) -> Result<(), Error> {
        if rects.is_empty() {
            return Ok(());
        }
        self.copy(target.dc, rects)
    }

    /// Copies `rect` of the framebuffer to `dc`, for example the one that
    /// `BeginPaint` returns for `WM_PAINT`.
    pub fn paint(&self, dc: HDC, rect: Rect) -> Result<(), Error> {
        self.copy(dc, &[rect])
    }

    /// Draws in the window of `target`, not in the framebuffer, the border
    /// of each of `rects`, `thickness` pixels wide. Presenting those
    /// rectangles again erases it.
    pub fn mark(
        &self,
        target: &WindowDc,
        rects: &[Rect],
        color: Rgb,
        thickness: u32,
    ) -> Result<(), Error> {
        if rects.is_empty() {
            return Ok(());
        }
        let brush = Brush::new(color)?;
        let bounds = Rect::from_size(self.size);
        let mut result = Ok(());
        for side in rects
            .iter()
            .flat_map(|rect| rect.intersection(bounds).border(thickness))
            .filter(|side| !side.is_empty())
        {
            let side = RECT {
                left: side.left,
                top: side.top,
                right: side.right,
                bottom: side.bottom,
            };
            // SAFETY: the DC and the brush are valid while `target` and
            // `brush` live, and `side` is a valid RECT.
            if unsafe { FillRect(target.dc, &side, brush.0) } == 0 && result.is_ok() {
                result = Err(Error::last("FillRect"));
            }
        }
        result
    }

    /// The rows of pixels from `top`, before `bottom`, that are together in
    /// the memory: the first one there, and how many.
    fn run(&self, top: i32, bottom: i32) -> (i32, i32) {
        // Both are inside the size in use, which fits in an i32, and so do
        // the rows of the memory.
        match self.rows.get(top as usize..bottom as usize) {
            Some(rows) if !rows.is_empty() => {
                let together = rows
                    .iter()
                    .zip(rows[0]..)
                    .take_while(|&(&row, next)| row == next)
                    .count();
                (rows[0] as i32, together as i32)
            }
            _ => (top, bottom - top),
        }
    }

    /// Copies `rects`, cut to the size in use, to `target`.
    fn copy(&self, target: HDC, rects: &[Rect]) -> Result<(), Error> {
        let bounds = Rect::from_size(self.size);
        let mut result = Ok(());
        for rect in rects {
            let area = rect.intersection(bounds);
            let mut top = area.top;
            while top < area.bottom && area.left < area.right {
                let (from, height) = self.run(top, area.bottom);
                // SAFETY: both DCs are valid, and the area is inside the
                // DIB, so GDI only reads its pixels. The area is inside the
                // size in use, so its sides fit in an i32.
                let copied = unsafe {
                    BitBlt(
                        target,
                        area.left,
                        top,
                        area.width() as i32,
                        height,
                        self.dib.dc,
                        area.left,
                        from,
                        SRCCOPY,
                    )
                };
                if copied == 0 && result.is_ok() {
                    result = Err(Error::last("BitBlt"));
                }
                top += height;
            }
        }
        // GDI can queue the copies and do them later. They read the pixels,
        // which the canvas can change as soon as this returns, so they must
        // be finished now.
        // SAFETY: GdiFlush has no preconditions.
        unsafe { GdiFlush() };
        result
    }
}

/// A DIB section selected in a memory device context, which owns both.
struct Dib {
    dc: HDC,
    bitmap: HBITMAP,
    /// The bitmap that the device context had before, which must be selected
    /// again before deleting `bitmap`.
    previous: HGDIOBJ,
    bits: NonNull<u32>,
    capacity: Size,
}

impl Dib {
    /// The memory for `size`: at least one pixel, because GDI does not create
    /// empty bitmaps.
    fn capacity_for(size: Size) -> Size {
        Size::new(size.width.max(1), size.height.max(1))
    }

    fn new(size: Size) -> Result<Self, Error> {
        let capacity = Self::capacity_for(size);
        let (Ok(width), Ok(height)) = (
            i32::try_from(capacity.width),
            i32::try_from(capacity.height),
        ) else {
            return Err(Error::too_big("CreateDIBSection"));
        };
        if (capacity.area())
            .checked_mul(4)
            .and_then(|bytes| isize::try_from(bytes).ok())
            .is_none()
        {
            return Err(Error::too_big("CreateDIBSection"));
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                // Negative: the first row in memory is the top one, as in
                // the window.
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };

        // SAFETY: with a null handle, CreateCompatibleDC creates a memory
        // device context compatible with the screen.
        let dc = unsafe { CreateCompatibleDC(ptr::null_mut()) };
        if dc.is_null() {
            return Err(Error::last("CreateCompatibleDC"));
        }
        let mut bits = ptr::null_mut();
        // SAFETY: `info` describes a 32-bit DIB without a colour table, and
        // `bits` receives the address of its pixels. Without a file mapping
        // (null section), GDI allocates the memory.
        let bitmap =
            unsafe { CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0) };
        let bits = NonNull::new(bits.cast::<u32>());
        let (false, Some(bits)) = (bitmap.is_null(), bits) else {
            let error = Error::last("CreateDIBSection");
            // SAFETY: the device context was created above, and nothing else
            // uses it.
            unsafe { DeleteDC(dc) };
            return Err(error);
        };
        // SAFETY: both handles are valid. A new memory device context has a
        // 1 × 1 bitmap selected, which is returned.
        let previous = unsafe { SelectObject(dc, bitmap) };
        if previous.is_null() {
            let error = Error::last("SelectObject");
            // SAFETY: both were created above, and nothing else uses them.
            unsafe {
                DeleteObject(bitmap);
                DeleteDC(dc);
            }
            return Err(error);
        }
        Ok(Self {
            dc,
            bitmap,
            previous,
            bits,
            capacity,
        })
    }
}

impl Drop for Dib {
    fn drop(&mut self) {
        // SAFETY: `new` created the device context and the bitmap, and
        // nothing else uses them. GDI requires that a bitmap is not selected
        // when it is deleted, so the previous one is selected first.
        unsafe {
            SelectObject(self.dc, self.previous);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

/// The device context of a window, on which a [`Surface`] is presented,
/// released when it is dropped.
///
/// It is meant to be kept while the window lives, if its class has a device
/// context for each window (`CS_OWNDC`): it is always the same one, and
/// Windows keeps it up to date when the window moves or changes its size.
pub struct WindowDc {
    dc: HDC,
    window: HWND,
}

impl WindowDc {
    pub fn get(window: HWND) -> Result<Self, Error> {
        match dc_of(window) {
            dc if dc.is_null() => Err(Error::last("GetDC")),
            dc => Ok(Self { dc, window }),
        }
    }

    /// Moves what the window shows in `area` `by` rows of pixels down, or up
    /// if it is negative, inside `area`: what goes out of it is lost, and
    /// the rows that nothing comes to keep what they had, to be presented
    /// next. It is Windows that copies the pixels, for less than what it
    /// costs to present them again.
    ///
    /// Returns whether it moved everything. If not, for example because
    /// Windows does not have a part of the window, all of `area` must be
    /// presented.
    pub fn scroll(&self, area: Rect, by: i32) -> bool {
        // The rows that nothing comes to.
        let uncovered = if by < 0 {
            Rect {
                top: area.bottom.saturating_add(by),
                ..area
            }
        } else {
            Rect {
                bottom: area.top.saturating_add(by),
                ..area
            }
        };
        if by == 0 || !area.contains(uncovered) || uncovered == area {
            return false;
        }
        // A part of the window that Windows is about to ask to paint, as when
        // the window grows, does not have its pixels yet. They would scroll
        // out of that part, the only one that is going to be painted.
        // SAFETY: GetUpdateRect accepts any handle, and null to ask only
        // whether there is such a part.
        if unsafe { GetUpdateRect(self.window, ptr::null_mut(), 0) } != 0 {
            return false;
        }
        let rect = RECT {
            left: area.left,
            top: area.top,
            right: area.right,
            bottom: area.bottom,
        };
        let mut update = RECT::default();
        // SAFETY: the DC is valid while `self` lives, the rectangles are
        // valid RECTs, and `update` receives the smallest one with all that
        // has to be painted. No region is asked for.
        let scrolled =
            unsafe { ScrollDC(self.dc, 0, by, &rect, &rect, ptr::null_mut(), &mut update) };
        let update = Rect::new(update.left, update.top, update.right, update.bottom);
        scrolled != 0 && uncovered.contains(update)
    }
}

/// The device context of `window`, which is a handle to a window, not null,
/// for which it would be the one of the screen; or null.
fn dc_of(window: HWND) -> HDC {
    // SAFETY: GetDC accepts any handle, which is not a pointer to memory of
    // this process, and returns null for one that is not a window.
    unsafe { GetDC(window) }
}

impl Drop for WindowDc {
    fn drop(&mut self) {
        // SAFETY: GetDC returned this device context for this window. If the
        // window is no longer there, neither is its device context, and
        // ReleaseDC does nothing.
        unsafe { ReleaseDC(self.window, self.dc) };
    }
}

/// A solid GDI brush, deleted when it is dropped.
struct Brush(HGDIOBJ);

impl Brush {
    fn new(color: Rgb) -> Result<Self, Error> {
        // SAFETY: CreateSolidBrush has no preconditions.
        let brush = unsafe { CreateSolidBrush(colorref(color)) };
        if brush.is_null() {
            return Err(Error::last("CreateSolidBrush"));
        }
        Ok(Self(brush))
    }
}

impl Drop for Brush {
    fn drop(&mut self) {
        // SAFETY: the brush was created in `new`, and it is no longer in use.
        unsafe { DeleteObject(self.0) };
    }
}

/// A quarter more than `value`.
fn with_room(value: u32) -> u32 {
    value.saturating_add(value / 4)
}

/// Converts a colour to a GDI `COLORREF`, which stores it as `0x00BBGGRR`.
const fn colorref(color: Rgb) -> COLORREF {
    color.r as u32 | (color.g as u32) << 8 | (color.b as u32) << 16
}

#[cfg(test)]
mod tests {
    use std::mem;

    use meiga_core::geometry::Point;

    use super::*;
    use crate::canvas::pixel;

    const GREEN: Rgb = Rgb::new(0x20, 0xc0, 0x40);

    #[test]
    fn resize_with_room_keeps_the_memory_while_it_fits() {
        let mut surface = Surface::new(Size::new(400, 300)).unwrap();
        assert_eq!(surface.capacity(), Size::new(400, 300));
        assert!(surface.resize(Size::new(420, 300), Fit::Room).unwrap());
        assert_eq!(surface.capacity(), Size::new(525, 375));
        assert!(!surface.resize(Size::new(500, 200), Fit::Room).unwrap());
        assert_eq!(surface.size(), Size::new(500, 200));
        assert!(surface.resize(Size::new(500, 200), Fit::Exact).unwrap());
        assert_eq!(surface.capacity(), Size::new(500, 200));
        assert!(!surface.resize(Size::new(500, 200), Fit::Exact).unwrap());
    }

    #[test]
    fn an_empty_size_still_has_memory() {
        let mut surface = Surface::new(Size::new(0, 0)).unwrap();
        assert_eq!(surface.capacity(), Size::new(1, 1));
        assert_eq!(surface.canvas().size(), Size::new(0, 0));
        assert!(!surface.resize(Size::new(0, 0), Fit::Exact).unwrap());
    }

    #[test]
    fn the_canvas_draws_in_the_memory_that_gdi_copies() {
        let mut source = Surface::new(Size::new(64, 32)).unwrap();
        source.resize(Size::new(40, 20), Fit::Room).unwrap();
        source.canvas().fill(Rect::new(10, 5, 20, 15), GREEN);
        let mut target = Surface::new(Size::new(64, 32)).unwrap();
        // Only the part inside the size in use (40 × 20) is copied.
        source
            .paint(target.dib.dc, Rect::new(0, 0, 64, 32))
            .unwrap();
        let canvas = target.canvas();
        assert_eq!(canvas.get(10, 5), Some(pixel(GREEN)));
        assert_eq!(canvas.get(19, 14), Some(pixel(GREEN)));
        assert_eq!(canvas.get(20, 14), Some(0));
        assert_eq!(canvas.get(9, 5), Some(0));
    }

    /// A colour for each row of pixels, and each column a step apart.
    fn colour(x: u32, y: u32) -> Rgb {
        Rgb::new(x as u8, y as u8, 0x80)
    }

    /// A surface of `size` with the pixels of `colour`.
    fn painted(size: Size) -> Surface {
        let mut surface = Surface::new(size).unwrap();
        paint(&mut surface);
        surface
    }

    /// Gives `surface` the pixels of `colour`.
    fn paint(surface: &mut Surface) {
        let size = surface.size();
        let mut canvas = surface.canvas();
        for y in 0..size.height {
            for x in 0..size.width {
                let at = Rect::new(x as i32, y as i32, x as i32 + 1, y as i32 + 1);
                canvas.fill(at, colour(x, y));
            }
        }
    }

    /// The row of `colour` that each row of `surface` has, whole.
    fn rows_of(surface: &mut Surface) -> Vec<u32> {
        let size = surface.size();
        let canvas = surface.canvas();
        (0..size.height)
            .map(|y| {
                let row = (canvas.get(0, y).unwrap() >> 8) & 0xff;
                for x in 0..size.width {
                    assert_eq!(canvas.get(x, y), Some(pixel(colour(x, row))), "({x}, {y})");
                }
                row
            })
            .collect()
    }

    /// What `surface` paints in `area`, on a surface that was empty.
    fn copied(surface: &Surface, area: Rect) -> Surface {
        let copy = Surface::new(surface.size()).unwrap();
        surface.paint(copy.dib.dc, area).unwrap();
        copy
    }

    #[test]
    fn rows_that_moved_are_drawn_and_painted_where_they_are_now() {
        // Three rows of text, of two rows of pixels each, from the second row
        // of pixels, and another row of pixels below them, in a memory with
        // more columns and more rows.
        let size = Size::new(5, 8);
        let mut surface = Surface::new(Size::new(4, 7)).unwrap();
        surface.resize(size, Fit::Room).unwrap();
        let memory = surface.capacity();
        assert!(memory.width > size.width && memory.height > size.height);
        paint(&mut surface);
        // The first one goes away, and the third one is new: it takes the
        // pixels of the first one.
        assert!(surface.move_rows(1, 2, &[Some(1), Some(2), None]));
        let moved = [0, 3, 4, 5, 6, 1, 2, 7];
        assert_eq!(rows_of(&mut surface), moved);
        let everything = Rect::from_size(size);
        assert_eq!(rows_of(&mut copied(&surface, everything)), moved);
        // A part of it, that starts and ends inside the rows.
        let part = Rect::new(1, 2, 4, 6);
        let mut copy = copied(&surface, part);
        let canvas = copy.canvas();
        for (y, &row) in (0..).zip(&moved) {
            for x in 0..5 {
                let inside = part.contains_point(Point::new(x as i32, y as i32));
                let wanted = if inside { pixel(colour(x, row)) } else { 0 };
                assert_eq!(canvas.get(x, y), Some(wanted), "({x}, {y})");
            }
        }
        // They are drawn there too: the new row, on the pixels that it took.
        surface.canvas().fill(Rect::new(0, 5, 5, 7), GREEN);
        let canvas = surface.canvas();
        assert_eq!(canvas.get(4, 6), Some(pixel(GREEN)));
        assert_eq!(canvas.get(4, 4), Some(pixel(colour(4, 6))));
        assert_eq!(canvas.get(4, 7), Some(pixel(colour(4, 7))));
        // They move again from where they are: back down.
        assert!(surface.move_rows(1, 2, &[None, Some(0), Some(1)]));
        let canvas = surface.canvas();
        assert_eq!(canvas.get(4, 1), Some(pixel(GREEN)));
        assert_eq!(canvas.get(4, 3), Some(pixel(colour(4, 3))));
        assert_eq!(canvas.get(4, 6), Some(pixel(colour(4, 6))));
    }

    #[test]
    fn rows_that_cannot_move_stay() {
        let mut surface = painted(Size::new(3, 7));
        // Too many for the size, repeated, or from out of them.
        assert!(!surface.move_rows(1, 2, &[Some(1), Some(0), None, None]));
        assert!(!surface.move_rows(1, 2, &[Some(1), Some(1), None]));
        assert!(!surface.move_rows(1, 2, &[Some(3), Some(1), None]));
        assert!(!surface.move_rows(1, 0, &[Some(1), Some(0)]));
        assert!(!surface.move_rows(u32::MAX, 2, &[Some(1), Some(0)]));
        assert!(surface.rows.is_empty());
        assert_eq!(rows_of(&mut surface), [0, 1, 2, 3, 4, 5, 6]);
        // As many as fit, in the whole surface.
        let around: Vec<_> = (0..7).map(|row| Some((row + 3) % 7)).collect();
        assert!(surface.move_rows(0, 1, &around));
        assert_eq!(rows_of(&mut surface), [3, 4, 5, 6, 0, 1, 2]);
    }

    #[test]
    fn the_rows_that_move_stay_in_few_pieces() {
        let size = Size::new(2, 12);
        // The rows that ten rows come from, 10 for none; and in how many
        // pieces they stay, with the one above and the one below them, when
        // they move so again and again.
        let moves = [
            // An editor: its text goes up, but its current line, in the
            // middle, stays: it and the one above it are new.
            ([1, 2, 3, 4, 10, 10, 7, 8, 9, 10], 4),
            // Its text goes down, with its current line near the top.
            ([10, 0, 1, 10, 10, 4, 5, 6, 7, 8], 4),
            // Three rows at once, with its current line at an edge.
            ([10, 4, 5, 6, 7, 8, 9, 10, 10, 10], 4),
            ([10, 10, 10, 0, 1, 2, 3, 4, 5, 10], 4),
            // Two parts, with a row between them that stays.
            ([1, 2, 3, 10, 4, 6, 7, 8, 9, 10], 7),
            ([10, 0, 1, 2, 4, 10, 5, 6, 7, 8], 7),
        ];
        for (line, most) in moves {
            let origin = line.map(|from| Some(from).filter(|&from| from < 10));
            let mut surface = painted(size);
            for _ in 0..30 {
                assert!(surface.move_rows(1, 1, &origin), "{line:?}");
                let breaks = surface.rows.windows(2).filter(|two| two[0] + 1 != two[1]);
                assert!(breaks.count() < most, "{line:?}: {:?}", surface.rows);
            }
        }
        // Two pairs of rows that change places make seven pieces, and three,
        // eight: too many.
        for (swapped, fits) in [([1, 0, 2, 4, 3, 5], true), ([1, 0, 3, 2, 5, 4], false)] {
            let mut origin: Vec<_> = (0..10).map(Some).collect();
            origin[..6].copy_from_slice(&swapped.map(Some));
            assert_eq!(painted(size).move_rows(1, 1, &origin), fits, "{origin:?}");
        }
    }

    #[test]
    fn rows_go_back_to_their_order_when_everything_is_drawn_again() {
        let size = Size::new(3, 6);
        let mut surface = painted(size);
        assert!(surface.move_rows(0, 2, &[Some(1), Some(2), None]));
        // The same size, in the same memory: they stay where they are.
        assert!(!surface.resize(size, Fit::Exact).unwrap());
        assert_eq!(rows_of(&mut surface), [2, 3, 4, 5, 0, 1]);
        // In order, the pixels are where they were: they must be drawn.
        surface.straighten();
        assert_eq!(rows_of(&mut surface), [0, 1, 2, 3, 4, 5]);
        // Another size loses them too, also in the same memory.
        assert!(surface.move_rows(0, 2, &[Some(1), Some(2), None]));
        assert!(surface.resize(Size::new(3, 5), Fit::Room).unwrap());
        assert!(surface.rows.is_empty());
        assert!(!surface.resize(Size::new(3, 4), Fit::Room).unwrap());
    }

    /// The device context of the memory of `shown`, as the one of a window,
    /// which must not be released.
    fn target(shown: &Surface) -> mem::ManuallyDrop<WindowDc> {
        mem::ManuallyDrop::new(WindowDc {
            dc: shown.dib.dc,
            window: ptr::null_mut(),
        })
    }

    #[test]
    fn a_window_shows_what_is_presented_and_its_marks() {
        let size = Size::new(9, 8);
        let mut shown = Surface::new(size).unwrap();
        let (surface, target) = (painted(size), target(&shown));
        let area = Rect::new(2, 1, 7, 6);
        surface.present(&target, &[area]).unwrap();
        surface.mark(&target, &[area], GREEN, 1).unwrap();
        // SAFETY: GdiFlush has no preconditions.
        unsafe { GdiFlush() };
        let inside = Rect::new(3, 2, 6, 5);
        let canvas = shown.canvas();
        for y in 0..size.height {
            for x in 0..size.width {
                let at = Point::new(x as i32, y as i32);
                let wanted = if inside.contains_point(at) {
                    pixel(colour(x, y))
                } else if area.contains_point(at) {
                    pixel(GREEN)
                } else {
                    0
                };
                assert_eq!(canvas.get(x, y), Some(wanted), "({x}, {y})");
            }
        }
    }

    /// What a window with the pixels of `colour` shows after `area` scrolls
    /// `by`, as the row of `colour` that each of its rows has there, or
    /// `None` if it did not.
    fn scrolled(size: Size, area: Rect, by: i32) -> Option<Vec<u32>> {
        let mut shown = painted(size);
        let scrolled = target(&shown).scroll(area, by);
        // SAFETY: GdiFlush has no preconditions.
        unsafe { GdiFlush() };
        scrolled.then(|| {
            let canvas = shown.canvas();
            (0..size.height)
                .map(|y| {
                    for x in 0..size.width {
                        let inside = area.contains_point(Point::new(x as i32, y as i32));
                        if !inside {
                            assert_eq!(canvas.get(x, y), Some(pixel(colour(x, y))));
                        }
                    }
                    let x = area.left as u32;
                    (canvas.get(x, y).unwrap() >> 8) & 0xff
                })
                .collect()
        })
    }

    #[test]
    fn a_window_scrolls_inside_an_area() {
        let size = Size::new(9, 10);
        let area = Rect::new(2, 1, 7, 8);
        // Up, two rows: the last ones of the area keep what they had.
        assert_eq!(
            scrolled(size, area, -2).unwrap(),
            [0, 3, 4, 5, 6, 7, 6, 7, 8, 9]
        );
        // Down, three rows: the first ones keep it.
        assert_eq!(
            scrolled(size, area, 3).unwrap(),
            [0, 1, 2, 3, 1, 2, 3, 4, 8, 9]
        );
        // Nothing would be left of it, or nothing moves.
        for by in [7, -7, 8, i32::MIN, i32::MAX, 0] {
            assert_eq!(scrolled(size, area, by), None, "{by}");
        }
        // The rows that come from out of the pixels must be presented.
        assert_eq!(scrolled(size, Rect::new(2, 5, 7, 14), -2), None);
    }

    #[test]
    fn colorref_stores_blue_green_red() {
        assert_eq!(colorref(Rgb::new(0x12, 0x34, 0x56)), 0x0056_3412);
    }
}
