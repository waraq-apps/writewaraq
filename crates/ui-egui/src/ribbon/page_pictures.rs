//! Our own small page pictures for Layout's Margins, Orientation, Size and Columns menus: the real page, drawn to its
//! proportions, with its margins and its columns of text lines, in the row's ink. Drawn from the setting each row
//! chooses, so every picture shows what the row does (no copied artwork).

use egui::{Color32, Painter, Rect, Stroke, pos2, vec2};
use waraq::ui::primitives::Glyph;
use waraq::ui::style::UiTokens;

/// How a page's text is split into columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Split {
    /// `n` equal columns.
    Equal(u8),
    /// Word's Left preset: a narrow column, then a wide one.
    Left,
    /// Word's Right preset: a wide column, then a narrow one.
    Right,
}

/// A page picture: the page's width and height and its top, bottom, left and right margins, in points (whole
/// points), and how its text is split.
#[derive(waraq::ui::contract::MemoProps)]
pub(crate) struct PagePicture {
    size: [u16; 2],
    margins: [u16; 4],
    /// 0 = equal columns, 1 = Left, 2 = Right.
    preset: u8,
    columns: u8,
}

/// Whole points of a length, for the picture's key.
fn points(v: f32) -> u16 {
    v.abs().round().clamp(0.0, f32::from(u16::MAX)) as u16
}

impl PagePicture {
    /// The page `w` × `h` points with margins `[top, bottom, left, right]` and its text split as `split`.
    pub(crate) fn new(w: f32, h: f32, margins: [f32; 4], split: Split) -> Self {
        let (preset, columns) = match split {
            Split::Equal(n) => (0, n.max(1)),
            Split::Left => (1, 2),
            Split::Right => (2, 2),
        };
        PagePicture { size: [points(w).max(1), points(h).max(1)], margins: margins.map(points), preset, columns }
    }

    /// The page's rectangle in `rect`: as tall or as wide as the room allows, at its own proportions, on whole pixels.
    fn page_in(&self, rect: Rect, ppp: f32) -> Rect {
        let (w, h) = (f32::from(self.size[0]), f32::from(self.size[1]));
        let scale = (rect.width() / w).min(rect.height() / h);
        let snap = |v: f32| (v * ppp).round() / ppp;
        let size = vec2(snap(w * scale).max(2.0 / ppp), snap(h * scale).max(2.0 / ppp));
        let min = pos2(snap(rect.center().x - size.x / 2.0), snap(rect.center().y - size.y / 2.0));
        Rect::from_min_size(min, size)
    }

    /// The text columns' rectangles inside `body`, left to right.
    fn columns_in(&self, body: Rect, gap: f32) -> Vec<Rect> {
        let shares: Vec<f32> = match (self.preset, self.columns) {
            (1, _) => vec![1.0, 2.0],
            (2, _) => vec![2.0, 1.0],
            (_, n) => vec![1.0; usize::from(n.max(1))],
        };
        let total: f32 = shares.iter().sum();
        let room = (body.width() - gap * (shares.len() as f32 - 1.0)).max(0.0);
        let mut x = body.left();
        shares
            .iter()
            .map(|share| {
                let w = room * share / total;
                let r = Rect::from_min_max(pos2(x, body.top()), pos2(x + w, body.bottom()));
                x += w + gap;
                r
            })
            .collect()
    }
}

impl Glyph for PagePicture {
    fn paint(&self, painter: &Painter, _tokens: &UiTokens, rect: Rect, color: Color32, mirrored: bool) {
        let ppp = painter.ctx().pixels_per_point();
        let hair = 1.0 / ppp;
        let page = self.page_in(rect, ppp);
        let scale = page.width() / f32::from(self.size[0]);
        // The sheet: a faint fill and its edge in the ink.
        painter.rect_filled(page, 0.0, color.gamma_multiply(0.08));
        painter.rect_stroke(page.shrink(hair / 2.0), 0.0, Stroke::new(hair, color), egui::StrokeKind::Inside);
        let [top, bottom, mut left, mut right] = self.margins.map(|m| f32::from(m) * scale);
        if mirrored {
            std::mem::swap(&mut left, &mut right);
        }
        let body = Rect::from_min_max(pos2(page.left() + left, page.top() + top), pos2(page.right() - right, page.bottom() - bottom));
        if body.width() < hair || body.height() < hair {
            return;
        }
        // The text: grey lines a little apart, in every column.
        let pitch = (body.height() / 7.0).clamp(2.0 * hair, 3.0);
        let line = Stroke::new(hair.max(pitch * 0.45), color.gamma_multiply(0.55));
        let mut columns = self.columns_in(body, (body.width() * 0.08).max(hair * 2.0));
        if mirrored {
            columns.reverse();
        }
        for column in columns {
            let mut y = body.top() + line.width / 2.0;
            while y <= body.bottom() {
                painter.line_segment([pos2(column.left(), y), pos2(column.right(), y)], line);
                y += pitch;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A landscape picture is wider than tall and a portrait one taller than wide, in the same room.
    #[test]
    fn the_page_keeps_its_proportions() {
        let room = Rect::from_min_size(pos2(0.0, 0.0), vec2(16.0, 16.0));
        let portrait = PagePicture::new(612.0, 792.0, [72.0; 4], Split::Equal(1)).page_in(room, 1.0);
        let landscape = PagePicture::new(792.0, 612.0, [72.0; 4], Split::Equal(1)).page_in(room, 1.0);
        assert!(portrait.height() > portrait.width() && landscape.width() > landscape.height());
        assert!(room.contains_rect(portrait) && room.contains_rect(landscape));
    }

    /// Word's Left preset puts the narrow column first and Right puts it last; equal columns share the width.
    #[test]
    fn the_columns_follow_the_preset() {
        let body = Rect::from_min_size(pos2(0.0, 0.0), vec2(31.0, 10.0));
        let left = PagePicture::new(612.0, 792.0, [72.0; 4], Split::Left).columns_in(body, 1.0);
        let right = PagePicture::new(612.0, 792.0, [72.0; 4], Split::Right).columns_in(body, 1.0);
        let three = PagePicture::new(612.0, 792.0, [72.0; 4], Split::Equal(3)).columns_in(body, 1.0);
        assert!(left[0].width() < left[1].width() && right[0].width() > right[1].width());
        assert_eq!(three.len(), 3);
        assert!((three[0].width() - three[2].width()).abs() < 0.01);
    }
}
