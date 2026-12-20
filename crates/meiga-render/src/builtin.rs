//! The characters that meiga draws itself, and not with the font (ADR 0053):
//! the box drawing characters and the block elements (U+2500–259F), the
//! separators of Powerline (U+E0B0–E0BF), and the sextants, the wedges and
//! the eighths of the legacy computing symbols (U+1FB00–1FB94), as Windows
//! Terminal does. Each one fills its cell exactly, whatever its size, so the
//! lines and the blocks of a cell meet the ones of the next cells without a
//! gap, also between rows, and the separators of Powerline, which the font of
//! the cells does not have, are drawn.
//!
//! Their shapes are the ones of Windows Terminal, in `tables.rs`: up to four
//! for each character, with their corners as fractions of the cell, some of
//! them moved by halves of the light line. They are rasterized here, on the
//! CPU: the lines and the rectangles end on whole pixels, so they are sharp,
//! and the diagonals, the arcs, the triangles and the half circles are
//! smooth, from 64 samples of each pixel.

#![forbid(unsafe_code)]

mod tables;

#[cfg(test)]
mod tests;

use meiga_core::geometry::Size;

/// A point of the cell, in pixels from its top-left corner, to the right and
/// down.
type Point = (f32, f32);

/// What an instruction draws, as in Windows Terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    /// A rectangle, a quarter, a half, three quarters or all of it covered.
    Filled25,
    Filled50,
    Filled75,
    Filled100,
    /// The inverse of a half shade, which, with a uniform shade, is a half
    /// shade too.
    Inverted50,
    /// A line from the start to the end, as thick as a light line, or two.
    LightLine,
    HeavyLine,
    /// The outline of a rectangle, or of one with its corners rounded, as
    /// thick as a light line.
    EmptyRect,
    RoundRect,
    /// An ellipse, centred at the start, with the end as its two radii; or
    /// its outline, as thick as a light line.
    FilledEllipse,
    EmptyEllipse,
    /// The corners of a polygon, the start and the end of each instruction
    /// whose horizontal position is not `Min`: filled, or its open outline,
    /// as thick as a light line.
    FilledPath,
    LinePath,
}

/// A position in the cell: a fraction of its width or of its height, and a
/// number of light lines to add, as in Windows Terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pos {
    /// Outside the cell, half a cell before it and after it: the shape goes
    /// on past the edge. In a path, a `Min` start or end is not a corner.
    Min,
    Max,
    P0,
    P0Add0_5,
    P1,
    P1Sub0_5,
    P1_2,
    P1_2Sub0_5,
    P1_2Add0_5,
    P1_2Sub1,
    P1_2Add1,
    P1_4,
    P3_4,
    P2_6,
    P3_6,
    P5_6,
    P1_8,
    P3_8,
    P5_8,
    P7_8,
    P2_9,
    P3_9,
    P5_9,
    P6_9,
    P8_9,
    P2_12,
    P3_12,
    P5_12,
    P6_12,
    P8_12,
    P9_12,
    P11_12,
}

impl Pos {
    /// The fraction of the cell and the light lines to add. The fractions
    /// are computed in `f32`, as Windows Terminal does, so the same shape
    /// ends on the same pixels.
    const fn value(self) -> (f32, f32) {
        match self {
            Pos::Min => (-0.5, 0.0),
            Pos::Max => (1.5, 0.0),
            Pos::P0 => (0.0, 0.0),
            Pos::P0Add0_5 => (0.0, 0.5),
            Pos::P1 => (1.0, 0.0),
            Pos::P1Sub0_5 => (1.0, -0.5),
            Pos::P1_2 => (1.0 / 2.0, 0.0),
            Pos::P1_2Sub0_5 => (1.0 / 2.0, -0.5),
            Pos::P1_2Add0_5 => (1.0 / 2.0, 0.5),
            Pos::P1_2Sub1 => (1.0 / 2.0, -1.0),
            Pos::P1_2Add1 => (1.0 / 2.0, 1.0),
            Pos::P1_4 => (1.0 / 4.0, 0.0),
            Pos::P3_4 => (3.0 / 4.0, 0.0),
            Pos::P2_6 => (2.0 / 6.0, 0.0),
            Pos::P3_6 => (3.0 / 6.0, 0.0),
            Pos::P5_6 => (5.0 / 6.0, 0.0),
            Pos::P1_8 => (1.0 / 8.0, 0.0),
            Pos::P3_8 => (3.0 / 8.0, 0.0),
            Pos::P5_8 => (5.0 / 8.0, 0.0),
            Pos::P7_8 => (7.0 / 8.0, 0.0),
            Pos::P2_9 => (2.0 / 9.0, 0.0),
            Pos::P3_9 => (3.0 / 9.0, 0.0),
            Pos::P5_9 => (5.0 / 9.0, 0.0),
            Pos::P6_9 => (6.0 / 9.0, 0.0),
            Pos::P8_9 => (8.0 / 9.0, 0.0),
            Pos::P2_12 => (2.0 / 12.0, 0.0),
            Pos::P3_12 => (3.0 / 12.0, 0.0),
            Pos::P5_12 => (5.0 / 12.0, 0.0),
            Pos::P6_12 => (6.0 / 12.0, 0.0),
            Pos::P8_12 => (8.0 / 12.0, 0.0),
            Pos::P9_12 => (9.0 / 12.0, 0.0),
            Pos::P11_12 => (11.0 / 12.0, 0.0),
        }
    }
}

/// One shape of a character: its kind, and its start and end, horizontal
/// and vertical.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Instruction {
    shape: Shape,
    begin: [Pos; 2],
    end: [Pos; 2],
}

/// An instruction, in the order of the tables of Windows Terminal.
const fn i(shape: Shape, begin_x: Pos, begin_y: Pos, end_x: Pos, end_y: Pos) -> Instruction {
    Instruction {
        shape,
        begin: [begin_x, begin_y],
        end: [end_x, end_y],
    }
}

/// How many characters meiga draws itself: all the ones of the tables but
/// U+1FB93, which Unicode has not assigned.
pub const COUNT: usize =
    tables::BOX_DRAWING.len() + tables::POWERLINE.len() + tables::LEGACY_COMPUTING.len() - 1;

/// The shapes of `c`, if meiga draws it.
fn instructions(c: char) -> Option<&'static [Instruction]> {
    let code = c as usize;
    let shapes: &[Instruction] = match code {
        0x2500..=0x259F => tables::BOX_DRAWING[code - 0x2500],
        0xE0B0..=0xE0BF => tables::POWERLINE[code - 0xE0B0],
        0x1_FB00..=0x1_FB94 => tables::LEGACY_COMPUTING[code - 0x1_FB00],
        _ => return None,
    };
    (!shapes.is_empty()).then_some(shapes)
}

/// Whether meiga draws `c` itself, and not with the font.
pub fn draws(c: char) -> bool {
    instructions(c).is_some()
}

/// Writes in `coverage`, a cell of `cell` pixels without ink, row after
/// row, the coverage of `c`, from 0 (none) to 255 (all), if meiga draws it.
/// Returns whether it does: if not, or if `coverage` is smaller than the
/// cell, it writes nothing.
pub fn rasterize(c: char, cell: Size, coverage: &mut [u8]) -> bool {
    let Some(shapes) = instructions(c) else {
        return false;
    };
    let (width, height) = (cell.width as usize, cell.height as usize);
    let area = width * height;
    if area == 0 || coverage.len() < area {
        return false;
    }
    let mut mask = Mask {
        width,
        height,
        coverage: vec![0.0; area],
    };
    draw(&mut mask, shapes, cell.width as f32, cell.height as f32);
    for (out, &value) in coverage.iter_mut().zip(&mask.coverage) {
        // Between 0 and 1, so the conversion neither saturates nor wraps.
        *out = (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    }
    true
}

/// The coverage of a cell, from 0 to 1, while its shapes are drawn.
struct Mask {
    width: usize,
    height: usize,
    coverage: Vec<f32>,
}

impl Mask {
    /// Adds `amount` of coverage to the pixel (`x`, `y`), over what it has,
    /// as Direct2D draws one shape over another.
    fn add(&mut self, x: usize, y: usize, amount: f32) {
        let pixel = &mut self.coverage[y * self.width + x];
        *pixel += amount * (1.0 - *pixel);
    }

    /// Covers `alpha` of the part of each pixel that is inside the
    /// rectangle from (`left`, `top`) to (`right`, `bottom`).
    fn rect(&mut self, left: f32, top: f32, right: f32, bottom: f32, alpha: f32) {
        let (left, right) = (left.min(right), left.max(right));
        let (top, bottom) = (top.min(bottom), top.max(bottom));
        let (columns, rows) = (
            self.span(left, right, self.width),
            self.span(top, bottom, self.height),
        );
        for y in rows.clone() {
            let down = overlap(y, top, bottom);
            for x in columns.clone() {
                let amount = down * overlap(x, left, right) * alpha;
                if amount > 0.0 {
                    self.add(x, y, amount);
                }
            }
        }
    }

    /// Covers each pixel from `left` to `right` and from `top` to `bottom`
    /// as much as `inside` holds for its samples, 8 × 8 of them, at the
    /// middle of each of their squares.
    fn sample(
        &mut self,
        left: f32,
        top: f32,
        right: f32,
        bottom: f32,
        inside: impl Fn(f32, f32) -> bool,
    ) {
        const SIDE: usize = 8;
        let (columns, rows) = (
            self.span(left, right, self.width),
            self.span(top, bottom, self.height),
        );
        for y in rows {
            for x in columns.clone() {
                let mut count = 0;
                for sy in 0..SIDE {
                    let py = y as f32 + (sy as f32 + 0.5) / SIDE as f32;
                    for sx in 0..SIDE {
                        let px = x as f32 + (sx as f32 + 0.5) / SIDE as f32;
                        count += usize::from(inside(px, py));
                    }
                }
                if count > 0 {
                    self.add(x, y, count as f32 / (SIDE * SIDE) as f32);
                }
            }
        }
    }

    /// The pixels from `start` to `end`, of `count`, that the cell has.
    fn span(&self, start: f32, end: f32, count: usize) -> std::ops::Range<usize> {
        // Rounded out to whole pixels, and cut to the cell, so the
        // conversions neither saturate nor wrap.
        let first = start.floor().clamp(0.0, count as f32) as usize;
        let last = end.ceil().clamp(0.0, count as f32) as usize;
        first..last.max(first)
    }
}

/// How much of the pixel `index`, from `index` to `index + 1`, is between
/// `start` and `end`.
fn overlap(index: usize, start: f32, end: f32) -> f32 {
    let index = index as f32;
    (end.min(index + 1.0) - start.max(index)).max(0.0)
}

/// Draws `shapes` in `mask`, a cell of `width` × `height` pixels.
fn draw(mask: &mut Mask, shapes: &[Instruction], width: f32, height: f32) {
    // A sixth of the width of the cell is about the light line of the box
    // drawing characters of Cascadia Mono, and five of them, the radius of
    // its arcs, as Windows Terminal measured.
    let light = (width / 6.0).round().max(1.0);
    let radius = (light * 5.0).min(width.min(height) * 0.5);
    let mut corners: Vec<Point> = Vec::new();
    for instruction in shapes {
        let shape = instruction.shape;
        let place = |pos: Pos, size: f32| {
            let (fraction, lines) = pos.value();
            fraction * size + lines * light
        };
        let (begin_x, begin_y) = (
            place(instruction.begin[0], width),
            place(instruction.begin[1], height),
        );
        let (end_x, end_y) = (
            place(instruction.end[0], width),
            place(instruction.end[1], height),
        );
        let thickness = if shape == Shape::HeavyLine {
            light * 2.0
        } else {
            light
        };
        let half = thickness * 0.5;
        let hollow = matches!(shape, Shape::EmptyRect | Shape::RoundRect);
        let line = matches!(shape, Shape::LightLine | Shape::HeavyLine);
        // A stroke is centred on its path. To end on whole pixels, the
        // edges of a stroke are rounded, and not its middle; and the
        // positions are rounded in the cell, as in Windows Terminal, so
        // every cell of a size draws the same pixels.
        let offset_x = if hollow || (line && begin_x == end_x) {
            half
        } else {
            0.0
        };
        let offset_y = if hollow || (line && begin_y == end_y) {
            half
        } else {
            0.0
        };
        let begin = (
            (begin_x - offset_x).round() + offset_x,
            (begin_y - offset_y).round() + offset_y,
        );
        let end = (
            (end_x + offset_x).round() - offset_x,
            (end_y + offset_y).round() - offset_y,
        );
        match shape {
            Shape::Filled25 => mask.rect(begin.0, begin.1, end.0, end.1, 0.25),
            Shape::Filled50 | Shape::Inverted50 => mask.rect(begin.0, begin.1, end.0, end.1, 0.5),
            Shape::Filled75 => mask.rect(begin.0, begin.1, end.0, end.1, 0.75),
            Shape::Filled100 => mask.rect(begin.0, begin.1, end.0, end.1, 1.0),
            Shape::LightLine | Shape::HeavyLine => {
                if begin.0 == end.0 {
                    mask.rect(begin.0 - half, begin.1, end.0 + half, end.1, 1.0);
                } else if begin.1 == end.1 {
                    mask.rect(begin.0, begin.1 - half, end.0, end.1 + half, 1.0);
                } else {
                    stroke(mask, &[begin, end], thickness);
                }
            }
            Shape::EmptyRect => {
                let (left, top, right, bottom) = (begin.0, begin.1, end.0, end.1);
                mask.rect(left - half, top - half, right + half, top + half, 1.0);
                mask.rect(left - half, bottom - half, right + half, bottom + half, 1.0);
                mask.rect(left - half, top + half, left + half, bottom - half, 1.0);
                mask.rect(right - half, top + half, right + half, bottom - half, 1.0);
            }
            Shape::RoundRect => round_rect(mask, begin, end, radius, half),
            Shape::FilledEllipse => {
                // The centre and the radii are not rounded.
                let (centre, radii) = ((begin_x, begin_y), (end_x, end_y));
                ellipse(mask, centre, radii, None);
            }
            Shape::EmptyEllipse => ellipse(mask, (begin_x, begin_y), (end_x, end_y), Some(half)),
            Shape::FilledPath | Shape::LinePath => {
                if instruction.begin[0] != Pos::Min {
                    corners.push(begin);
                }
                if instruction.end[0] != Pos::Min {
                    corners.push(end);
                }
            }
        }
    }
    match shapes.first().map(|instruction| instruction.shape) {
        Some(Shape::FilledPath) => polygon(mask, &corners),
        Some(Shape::LinePath) => stroke(mask, &corners, light),
        _ => {}
    }
}

/// Draws the outline of the rectangle from `begin` to `end` with its
/// corners rounded to `radius`, `half` pixels to each side of it.
///
/// The radius is at most the room from each corner inside the cell to the
/// edges that its sides go to: so the curve ends straight on the edge of the
/// cell, as the line that meets it there. Windows Terminal does not limit
/// it, and when the line cannot be in the middle of the cell (an odd line in
/// an even cell, or the other way round), its arcs leave the cell half a
/// pixel before they end, a little off the line of the next cell.
fn round_rect(mask: &mut Mask, begin: Point, end: Point, radius: f32, half: f32) {
    let (cell_width, cell_height) = (mask.width as f32, mask.height as f32);
    let (left, top) = (begin.0.min(end.0), begin.1.min(end.1));
    let (right, bottom) = (begin.0.max(end.0), begin.1.max(end.1));
    let mut radius = radius;
    for (x, y, rightwards, downwards) in [
        (left, top, true, true),
        (right, top, false, true),
        (left, bottom, true, false),
        (right, bottom, false, false),
    ] {
        if (0.0..=cell_width).contains(&x) && (0.0..=cell_height).contains(&y) {
            let room_x = if rightwards { cell_width - x } else { x };
            let room_y = if downwards { cell_height - y } else { y };
            radius = radius.min(room_x).min(room_y);
        }
    }
    let centre = ((left + right) * 0.5, (top + bottom) * 0.5);
    let size = ((right - left) * 0.5, (bottom - top) * 0.5);
    let radius = radius.min(size.0).min(size.1);
    mask.sample(
        left - half,
        top - half,
        right + half,
        bottom + half,
        |x, y| {
            // How far the point is from the outline: negative inside.
            let qx = (x - centre.0).abs() - size.0 + radius;
            let qy = (y - centre.1).abs() - size.1 + radius;
            let outside = qx.max(0.0).hypot(qy.max(0.0));
            let distance = outside + qx.max(qy).min(0.0) - radius;
            distance.abs() <= half
        },
    );
}

/// Draws the ellipse centred at `centre` with `radii`, or, with `half`, its
/// outline, `half` pixels to each side of it.
fn ellipse(mask: &mut Mask, centre: Point, radii: (f32, f32), half: Option<f32>) {
    let grow = half.unwrap_or(0.0);
    let (outer, inner) = (
        (radii.0 + grow, radii.1 + grow),
        (radii.0 - grow, radii.1 - grow),
    );
    if outer.0 <= 0.0 || outer.1 <= 0.0 {
        return;
    }
    let within = |radii: (f32, f32), x: f32, y: f32| {
        let (dx, dy) = ((x - centre.0) / radii.0, (y - centre.1) / radii.1);
        dx * dx + dy * dy <= 1.0
    };
    mask.sample(
        centre.0 - outer.0,
        centre.1 - outer.1,
        centre.0 + outer.0,
        centre.1 + outer.1,
        |x, y| {
            within(outer, x, y)
                && (half.is_none() || inner.0 <= 0.0 || inner.1 <= 0.0 || !within(inner, x, y))
        },
    );
}

/// Fills the polygon with `corners`, which does not cross itself: each
/// pixel, as much as the exact area of it that the polygon covers, so a
/// polygon and its mirror image cover their pixels the same.
fn polygon(mask: &mut Mask, corners: &[Point]) {
    if corners.len() < 3 {
        return;
    }
    let (left, top, right, bottom) = bounds(corners);
    let (columns, rows) = (
        mask.span(left, right, mask.width),
        mask.span(top, bottom, mask.height),
    );
    let mut scratch = (Vec::new(), Vec::new());
    for y in rows {
        for x in columns.clone() {
            let area = area_in_pixel(corners, x as f32, y as f32, &mut scratch);
            if area > 0.0 {
                mask.add(x, y, area.min(1.0));
            }
        }
    }
}

/// How much of the pixel from (`x`, `y`) to (`x + 1`, `y + 1`) the polygon
/// with `corners` covers: the polygon cut to the pixel, one side after
/// another (Sutherland and Hodgman), and the area of what is left (the
/// shoelace formula). A concave polygon can leave edges of no width along
/// the sides of the pixel, which add no area.
fn area_in_pixel(corners: &[Point], x: f32, y: f32, scratch: &mut (Vec<Point>, Vec<Point>)) -> f32 {
    let (first, second) = scratch;
    clip(corners, first, |p| p.0 - x);
    clip(first, second, |p| x + 1.0 - p.0);
    clip(second, first, |p| p.1 - y);
    clip(first, second, |p| y + 1.0 - p.1);
    let mut twice = 0.0;
    for (index, &(ax, ay)) in second.iter().enumerate() {
        let (bx, by) = second[(index + 1) % second.len()];
        twice += ax * by - bx * ay;
    }
    (twice * 0.5).abs()
}

/// Writes in `out` the part of the polygon with `corners` where `inside` is
/// not negative: a line, where it is 0, cuts the polygon.
fn clip(corners: &[Point], out: &mut Vec<Point>, inside: impl Fn(Point) -> f32) {
    out.clear();
    let Some(&last) = corners.last() else {
        return;
    };
    let (mut previous, mut before) = (last, inside(last));
    for &corner in corners {
        let now = inside(corner);
        if (now >= 0.0) != (before >= 0.0) {
            // Where the edge crosses the line.
            let t = before / (before - now);
            out.push((
                previous.0 + (corner.0 - previous.0) * t,
                previous.1 + (corner.1 - previous.1) * t,
            ));
        }
        if now >= 0.0 {
            out.push(corner);
        }
        (previous, before) = (corner, now);
    }
}

/// Draws the open line through `points`, `thickness` pixels thick, centred
/// on it, with flat ends and pointed joins, as Direct2D draws a path by
/// default (a join whose point would be more than ten halves of the line
/// away is cut flat): the polygon of its outline, filled.
fn stroke(mask: &mut Mask, points: &[Point], thickness: f32) {
    const MITER_LIMIT: f32 = 10.0;
    let half = thickness * 0.5;
    let mut path: Vec<Point> = Vec::with_capacity(points.len());
    for &point in points {
        if path.last() != Some(&point) {
            path.push(point);
        }
    }
    if path.len() < 2 {
        return;
    }
    // The direction of each segment, and the normal to its left, of
    // length 1.
    let unit = |from: Point, to: Point| {
        let length = (to.0 - from.0).hypot(to.1 - from.1);
        ((to.0 - from.0) / length, (to.1 - from.1) / length)
    };
    let normal = |(dx, dy): Point| (-dy, dx);
    let offset = |point: Point, (nx, ny): Point, side: f32| {
        (point.0 + side * nx * half, point.1 + side * ny * half)
    };
    let (mut left, mut right) = (Vec::new(), Vec::new());
    let start = normal(unit(path[0], path[1]));
    left.push(offset(path[0], start, 1.0));
    right.push(offset(path[0], start, -1.0));
    for corner in path.windows(3) {
        let [a, v, b] = [corner[0], corner[1], corner[2]];
        let (incoming, outgoing) = (unit(a, v), unit(v, b));
        let (n1, n2) = (normal(incoming), normal(outgoing));
        let along = n1.0 * n2.0 + n1.1 * n2.1;
        for (side, outline) in [(1.0, &mut left), (-1.0, &mut right)] {
            if along <= -1.0 + 1e-6 {
                // The line goes back on itself: its end, flat.
                outline.push(offset(v, n1, side));
                outline.push(offset(v, n2, side));
                continue;
            }
            // Where the edges of the two segments on this side meet.
            let reach = side * half / (1.0 + along);
            let meet = (v.0 + (n1.0 + n2.0) * reach, v.1 + (n1.1 + n2.1) * reach);
            let ahead = (meet.0 - v.0) * incoming.0 + (meet.1 - v.1) * incoming.1;
            let length = (meet.0 - v.0).hypot(meet.1 - v.1);
            if ahead > 0.0 && length > MITER_LIMIT * half {
                outline.push(offset(v, n1, side));
                outline.push(offset(v, n2, side));
            } else {
                outline.push(meet);
            }
        }
    }
    let end = normal(unit(path[path.len() - 2], path[path.len() - 1]));
    left.push(offset(path[path.len() - 1], end, 1.0));
    right.push(offset(path[path.len() - 1], end, -1.0));
    left.extend(right.into_iter().rev());
    polygon(mask, &left);
}

/// The smallest rectangle with all of `points`.
fn bounds(points: &[Point]) -> (f32, f32, f32, f32) {
    let mut out = (
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    );
    for &(x, y) in points {
        out = (out.0.min(x), out.1.min(y), out.2.max(x), out.3.max(y));
    }
    out
}
