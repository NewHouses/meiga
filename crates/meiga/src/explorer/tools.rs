//! The buttons of the explorer (subphase 11.1, ADR 0070): how they look, and
//! what their tooltips say. Which ones each row has, and what they do, is in
//! the panel; where they go, in `meiga_core::ui::explorer`.

use meiga_core::color::Rgb;
use meiga_core::geometry::{Point, Rect};
use meiga_core::language;
use meiga_core::theme::Ui;
use meiga_core::ui::explorer::{Part, Tool};
use meiga_core::ui::tabbar::Side;
use meiga_render::Canvas;

use crate::tabbar::draw_side_chevron;

/// How much of the colour of the text the square of a button takes, out of
/// 255, under the pointer and while it is pressed: as the highlights of the
/// themes over their surfaces, here over the one of its row.
const HOVERED: u8 = 26;
const PRESSED: u8 = 41;

/// The inner points of a star, from its centre, out of 100 of the outer ones.
const INNER: f32 = 0.45;
/// The sines and the cosines of the turns between its points.
const SIN_36: f32 = 0.587_785_25;
const COS_36: f32 = 0.809_017;
const SIN_72: f32 = 0.951_056_5;
const COS_72: f32 = 0.309_017;

/// How a button looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Look {
    /// The pointer is on it.
    pub hovered: bool,
    /// The left button went down on it, and the pointer is still there.
    pub pressed: bool,
    /// Its folder is a favourite: its star is full, and in the yellow of the
    /// folders.
    pub starred: bool,
}

/// Draws `tool` in `square`, as `look` says, on a row in `background`.
pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    square: Rect,
    tool: Tool,
    look: Look,
    background: Rgb,
    ui: &Ui,
) {
    if !canvas.clip().intersects(square) {
        return;
    }
    // A button is a few dozen pixels, as its twentieths.
    let side = square.width() as i32;
    let at = |twentieths: i32| twentieths * side / 20;
    let highlight = match look {
        Look { pressed: true, .. } => background.mix(ui.text, PRESSED),
        Look { hovered: true, .. } => background.mix(ui.text, HOVERED),
        _ => background,
    };
    if highlight != background {
        canvas.fill_rounded(square, at(4) as u32, highlight, background);
    }
    let ink = if highlight == background {
        ui.file
    } else {
        ui.text
    };
    // As the ones of the glyphs of the bar: 1 at a scale of 100 %.
    let stroke = ((side + 10) / 20).max(1);
    // Twice as high as it is wide, for lines at 45 degrees.
    let chevron = |left: i32, width: i32| {
        let (left, top) = (square.left + at(left), square.top + side / 2 - width);
        Rect::new(left, top, left + width, top + 2 * width)
    };
    match tool {
        Tool::Star => {
            let corner = Point::new(square.left + at(3), square.top + at(3));
            let color = if look.starred { ui.folder } else { ink };
            draw_star(
                canvas,
                corner,
                at(17) - at(3),
                look.starred,
                color,
                highlight,
            );
        }
        Tool::Open => {
            // A prompt: a chevron, and a cursor after it, on its foot.
            let chevron = chevron(4, at(4));
            draw_side_chevron(canvas, chevron, stroke as u32, ink, Side::Right);
            let cursor = Rect::new(
                chevron.right + at(2),
                chevron.bottom - stroke,
                square.left + at(16),
                chevron.bottom,
            );
            canvas.fill(cursor, ink);
        }
        Tool::Enter => {
            draw_side_chevron(canvas, chevron(8, at(4)), stroke as u32, ink, Side::Right);
        }
    }
}

/// Draws a star of five points in the square of `side` pixels whose top-left
/// corner is `corner`, in `color`, on `background`, with smooth edges: `full`,
/// or only its outline.
fn draw_star(
    canvas: &mut Canvas<'_>,
    corner: Point,
    side: i32,
    full: bool,
    color: Rgb,
    background: Rgb,
) {
    // Its points on the sides touch the ones of the square, and its centre is
    // a bit below, since it has a point above and none below.
    let radius = side as f32 / (2.0 * SIN_72);
    let middle = side as f32 / 2.0;
    let centre = middle + radius * (1.0 - COS_36) / 2.0;
    let stroke = (side as f32 / 12.0).max(1.0);
    for y in 0..side {
        for x in 0..side {
            // The middle of the pixel, and how far the border is from it.
            let (right, up) = (x as f32 + 0.5 - middle, centre - y as f32 - 0.5);
            let inside = depth_in_star(right, up, radius);
            let covered = |border: f32| (border + 0.5).clamp(0.0, 1.0);
            let hole = if full { 0.0 } else { covered(inside - stroke) };
            let amount = ((covered(inside) - hole) * 255.0).round() as u8;
            let (left, top) = (corner.x + x, corner.y + y);
            canvas.fill(
                Rect::new(left, top, left + 1, top + 1),
                background.mix(color, amount),
            );
        }
    }
}

/// How far the point that is `right` and `up` from the centre of a star of
/// five points, `radius` from it, is inside its border: less than 0 outside.
fn depth_in_star(right: f32, up: f32, radius: f32) -> f32 {
    // The ten halves of its points are the same one, turned or in a mirror:
    // the mirrors at 0, 72 and 36 degrees from the top take the point to the
    // first one, from the top point to the inner one on its right.
    let mirror = |(x, y): (f32, f32), (cos, sin): (f32, f32)| {
        let past = (x * cos - y * sin).max(0.0);
        (x - 2.0 * past * cos, y + 2.0 * past * sin)
    };
    let (x, y) = mirror((right.abs(), up), (COS_72, SIN_72));
    let (x, y) = mirror((x.abs(), y), (COS_36, SIN_36));
    // The side of the star there, from its outer point to the inner one.
    let inner = radius * INNER;
    let (side_x, side_y) = (inner * SIN_36, inner * COS_36 - radius);
    let y = y - radius;
    let along = (x * side_x + y * side_y) / (side_x * side_x + side_y * side_y);
    let along = along.clamp(0.0, 1.0);
    let distance = (x - along * side_x).hypot(y - along * side_y);
    if side_x * y - side_y * x < 0.0 {
        distance
    } else {
        -distance
    }
}

/// What the tooltip of `part`, a button of the panel, says: what it does with
/// its folder, which is a favourite if `starred`, and the keys that do the
/// same, with the folder that is selected or with the one of the panel.
pub(super) fn tip(part: Part, starred: bool) -> Option<&'static str> {
    Some(match part {
        Part::HeaderTool(Tool::Open) => language::pick(
            "New tab here (Ctrl+Shift+Enter)",
            "Nova tab eiquí (Ctrl+Maiús+Intro)",
        ),
        Part::HeaderTool(Tool::Star) if starred => language::pick(
            "Remove from favourites (Ctrl+Shift+D)",
            "Quitar dos favoritos (Ctrl+Maiús+D)",
        ),
        Part::HeaderTool(Tool::Star) => language::pick(
            "Add to favourites (Ctrl+Shift+D)",
            "Engadir aos favoritos (Ctrl+Maiús+D)",
        ),
        Part::EntryTool(_, Tool::Open) => {
            language::pick("New tab here (Ctrl+Enter)", "Nova tab eiquí (Ctrl+Intro)")
        }
        Part::EntryTool(_, Tool::Star) | Part::FavoriteTool(_, Tool::Star) => {
            if starred {
                language::pick(
                    "Remove from favourites (Ctrl+D)",
                    "Quitar dos favoritos (Ctrl+D)",
                )
            } else {
                language::pick(
                    "Add to favourites (Ctrl+D)",
                    "Engadir aos favoritos (Ctrl+D)",
                )
            }
        }
        Part::FavoriteTool(_, Tool::Enter) => {
            language::pick("Show it here (Right)", "Mostralo eiquí (Dereita)")
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use meiga_core::geometry::Size;
    use meiga_core::theme;
    use meiga_render::pixel;

    use super::*;

    const UI: Ui = theme::DEFAULT.ui;
    const ROW: Rgb = UI.surface;

    /// The pixels of `tool`, `side` pixels wide, as `look` says.
    fn pixels(tool: Tool, side: i32, look: Look) -> Vec<u32> {
        let size = Size::new(side as u32, side as u32);
        let mut pixels = vec![pixel(ROW); size.area() as usize];
        let mut canvas = Canvas::new(&mut pixels, size, side as usize).unwrap();
        let square = Rect::from_size(size);
        draw(&mut canvas, square, tool, look, ROW, &UI);
        pixels
    }

    /// `pixels`, rows of `side`, as text: `#` for `ink`, `.` for the row, and
    /// `+` for a mix of them.
    fn picture(pixels: &[u32], side: i32, ink: Rgb) -> Vec<String> {
        let letter = |&value: &u32| match value {
            value if value == pixel(ink) => '#',
            value if value == pixel(ROW) => '.',
            _ => '+',
        };
        pixels
            .chunks(side as usize)
            .map(|row| row.iter().map(letter).collect())
            .collect()
    }

    #[test]
    fn a_prompt_opens_a_tab_and_a_chevron_goes_there() {
        let art = |tool, side| picture(&pixels(tool, side, Look::default()), side, UI.file);
        let blank = ".".repeat(20);
        let prompt = [
            "....#...............",
            ".....#..............",
            "......#.............",
            ".......#............",
            ".......#............",
            "......#.............",
            ".....#..............",
            "....#.....######....",
        ];
        let chevron = prompt.map(|row| format!("....{}........", &row[..8]));
        for (tool, shape) in [
            (Tool::Open, prompt.map(str::to_owned)),
            (Tool::Enter, chevron),
        ] {
            let art = art(tool, 20);
            assert_eq!(art[6..14], shape, "{tool:?}");
            assert!(art[..6].iter().chain(&art[14..]).all(|row| *row == blank));
        }
        // At 150 %, the lines are two pixels thick.
        let big = art(Tool::Open, 30);
        assert_eq!(big[9], "......##......................");
        assert_eq!(big[18], ".......###....................");
        assert_eq!(big[19], "......###......#########......");
        assert_eq!(big[20], "......##.......#########......");
    }

    #[test]
    fn the_star_is_full_if_its_folder_is_a_favourite() {
        let full = Look {
            starred: true,
            ..Look::default()
        };
        for side in [20, 25, 30, 40] {
            let empty = picture(&pixels(Tool::Star, side, Look::default()), side, UI.file);
            let full = picture(&pixels(Tool::Star, side, full), side, UI.folder);
            for star in [&empty, &full] {
                // The same on both sides, in the middle 14 of its 20 parts,
                // whose sides its points reach.
                let inside = (side * 3 / 20) as usize..(side * 17 / 20) as usize;
                for (y, row) in star.iter().enumerate() {
                    let middle = &row[inside.clone()];
                    assert_eq!(middle.chars().rev().collect::<String>(), middle, "{side}");
                    let outside = [&row[..inside.start], &row[inside.end..]].concat();
                    assert!(outside.chars().all(|c| c == '.'), "{side}, {y}");
                }
                let reaches = |row: &String| &row[inside.start..=inside.start] != ".";
                assert!(star.iter().any(reaches), "{side}");
            }
            // Its centre, which only the full one has.
            let centre = (side / 2) as usize;
            assert_eq!(&full[centre][centre..=centre], "#", "{side}");
            assert_eq!(&empty[centre][centre..=centre], ".", "{side}");
            // And both end at the same pixels.
            for (empty, full) in empty.iter().zip(&full) {
                let edges = |row: &str| (row.find(['#', '+']), row.rfind(['#', '+']));
                assert_eq!(edges(empty), edges(full), "{side}");
            }
        }
        // At 100 %, without the 3 pixels around them.
        let empty = [
            "......++......",
            "......++......",
            "......++......",
            ".....++++.....",
            ".....++++.....",
            "+++++#++#+++++",
            "++++++..++++++",
            "..+++....+++..",
            "...++....++...",
            "...++.++.++...",
            "...++++++++...",
            "...++++++++...",
            "..+#++..++#+..",
            "..++......++..",
        ];
        let starred = [
            "......++......",
            "......++......",
            "......++......",
            ".....+##+.....",
            ".....+##+.....",
            "+++++####+++++",
            "++##########++",
            "..+########+..",
            "...+######+...",
            "...+######+...",
            "...+######+...",
            "...+#++++#+...",
            "..+#++..++#+..",
            "..++......++..",
        ];
        for (look, ink, star) in [
            (Look::default(), UI.file, empty),
            (full, UI.folder, starred),
        ] {
            let rows = picture(&pixels(Tool::Star, 20, look), 20, ink);
            let rows: Vec<&str> = rows[3..17].iter().map(|row| &row[3..17]).collect();
            assert_eq!(rows, star);
        }
    }

    #[test]
    fn its_square_tells_the_pointer_and_the_press() {
        let look = |hovered, pressed| Look {
            hovered,
            pressed,
            starred: false,
        };
        let has = |look: Look, color: Rgb| {
            let pixels = pixels(Tool::Open, 20, look);
            (
                pixels[10 * 20 + 1] == pixel(color),
                pixels.contains(&pixel(UI.text)),
            )
        };
        assert_eq!(has(look(false, false), ROW), (true, false));
        assert_eq!(
            has(look(true, false), ROW.mix(UI.text, HOVERED)),
            (true, true)
        );
        assert_eq!(
            has(look(true, true), ROW.mix(UI.text, PRESSED)),
            (true, true)
        );
        // Its corners are round.
        assert_eq!(pixels(Tool::Open, 20, look(true, true))[0], pixel(ROW));
    }
}
