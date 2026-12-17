//! The Waraq family's shared icon set (`waraq-icons`) as value glyphs.
//!
//! The framework's SVG set draws white shapes and tints them, so a coloured icon with gradients cannot go
//! through it. A shared icon is rasterised here from the set's own SVG text (the size, theme and layout
//! direction decide which file) and painted as a picture. Only the commands in [`MAP`] use it; every other
//! command keeps the app's own drawing until the set has an icon for it.

use std::collections::HashMap;

use waraq::svg::tree::draw::{resvg, tiny_skia};
use waraq::ui::primitives::Glyph;
use waraq::ui::style::UiTokens;
use egui::{Color32, ColorImage, Context, Painter, Rect, TextureHandle, TextureOptions};

/// One shared icon, by id.
#[derive(waraq::ui::contract::MemoProps)]
pub(crate) struct Shared {
    #[memo_props(address = "shared icons are items of the static `SHARED`")]
    id: &'static str,
}

/// The shared ids this app draws, one value glyph each.
pub(super) static SHARED: &[Shared] = &[
    Shared { id: "save" },
    Shared { id: "undo" },
    Shared { id: "redo" },
    Shared { id: "paste" },
    Shared { id: "cut" },
    Shared { id: "copy" },
    Shared { id: "bold" },
    Shared { id: "italic" },
    Shared { id: "underline" },
    Shared { id: "bullets" },
    Shared { id: "numbering" },
    Shared { id: "table" },
    Shared { id: "picture" },
    Shared { id: "chart" },
    Shared { id: "find" },
    Shared { id: "comment" },
    Shared { id: "highlight" },
    Shared { id: "font_color" },
    Shared { id: "clear_format" },
    Shared { id: "align_start" },
    Shared { id: "align_center" },
    Shared { id: "align_end" },
    Shared { id: "shape" },
];

/// The app's icon name -> the shared id, for the Home tab first. `alignLeft` is the logical start: it is
/// already the right edge in an Arabic window, and the set mirrors `align_start` itself under right-to-left.
pub(super) static MAP: &[(&str, &str)] = &[
    ("save", "save"),
    ("undo", "undo"),
    ("redo", "redo"),
    ("paste", "paste"),
    ("cut", "cut"),
    ("copy", "copy"),
    ("bold", "bold"),
    ("italic", "italic"),
    ("underline", "underline"),
    ("bullets", "bullets"),
    ("numbering", "numbering"),
    ("table", "table"),
    ("picture", "picture"),
    ("chart", "chart"),
    ("find", "find"),
    ("comment", "comment"),
    ("highlight", "highlight"),
    ("fontcolor", "font_color"),
    ("clear", "clear_format"),
    ("alignLeft", "align_start"),
    ("alignCenter", "align_center"),
    ("alignRight", "align_end"),
    ("shapes", "shape"),
];

/// The glyph the app's icon `name` is drawn with, when the shared set has it.
pub(super) fn find(name: &str) -> Option<&'static Shared> {
    let id = MAP.iter().find(|(own, _)| *own == name)?.1;
    SHARED.iter().find(|s| s.id == id)
}

/// The pictures made so far: (id, pixels, dark, mirrored) -> texture.
type Made = HashMap<(&'static str, u32, bool, bool), TextureHandle>;

/// The SVG text at `size` logical points, rasterised to `px` pixels square.
fn raster(id: &str, size: u16, px: u32, dark: bool, mirrored: bool) -> Option<ColorImage> {
    let theme = if dark { waraq_icons::Theme::Dark } else { waraq_icons::Theme::Light };
    let text = waraq_icons::svg(id, size, theme, mirrored)?;
    let tree = resvg::usvg::Tree::from_str(&text, &resvg::usvg::Options::default()).ok()?;
    let mut pixmap = tiny_skia::Pixmap::new(px, px)?;
    let scale = px as f32 / tree.size().width().max(1.0);
    resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    Some(ColorImage::from_rgba_premultiplied([px as usize, px as usize], pixmap.data()))
}

impl Shared {
    /// The texture for this icon at the rectangle's size, made once and kept in the context.
    fn texture(&self, ctx: &Context, rect: Rect, dark: bool, mirrored: bool) -> Option<TextureHandle> {
        let size = rect.width().min(rect.height()).round().max(1.0) as u16;
        let px = (f32::from(size) * ctx.pixels_per_point()).round().max(1.0) as u32;
        let key = (self.id, px, dark, mirrored);
        let store = egui::Id::new("waraq-shared-icons");
        let cached = ctx.data_mut(|d| d.get_temp_mut_or_default::<Made>(store).get(&key).cloned());
        if cached.is_some() {
            return cached;
        }
        let image = raster(self.id, size, px, dark, mirrored)?;
        let handle = ctx.load_texture(format!("shared-icon-{}-{px}-{dark}-{mirrored}", self.id), image, TextureOptions::LINEAR);
        ctx.data_mut(|d| d.get_temp_mut_or_default::<Made>(store).insert(key, handle.clone()));
        Some(handle)
    }
}

impl Glyph for Shared {
    fn directional(&self) -> bool {
        waraq_icons::info(self.id).is_some_and(|i| i.directional)
    }

    /// `mirrored` is the framework's "this directional glyph is painted under right-to-left"; the set mirrors
    /// itself from it, so the icon is not flipped a second time.
    fn paint(&self, painter: &Painter, _tokens: &UiTokens, rect: Rect, _color: Color32, mirrored: bool) {
        let ctx = painter.ctx();
        let dark = ctx.global_style().visuals.dark_mode;
        let side = rect.width().min(rect.height());
        let square = Rect::from_center_size(rect.center(), egui::vec2(side, side));
        if let Some(texture) = self.texture(ctx, square, dark, mirrored) {
            painter.image(texture.id(), square, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every mapped command has a shared glyph, and every shared id exists in the set.
    #[test]
    fn every_mapped_id_resolves_in_the_set() {
        for (own, id) in MAP {
            assert!(find(own).is_some(), "{own} has no glyph");
            assert!(waraq_icons::info(id).is_some(), "{id} is not in waraq-icons");
        }
    }

    /// The set draws in both themes, and the directional icons differ under right-to-left.
    #[test]
    fn light_dark_and_right_to_left_are_drawn() {
        for s in SHARED {
            let light = raster(s.id, 20, 20, false, false).expect("light");
            let dark = raster(s.id, 20, 20, true, false).expect("dark");
            assert!(light.pixels.iter().any(|p| p.a() > 0), "{} is empty", s.id);
            assert_ne!(light.pixels, dark.pixels, "{} is the same in both themes", s.id);
        }
        let ltr = raster("align_start", 20, 20, false, false).expect("ltr");
        let rtl = raster("align_start", 20, 20, false, true).expect("rtl");
        assert_ne!(ltr.pixels, rtl.pixels, "align_start does not mirror");
        assert!(Shared { id: "undo" }.directional() && !Shared { id: "save" }.directional());
    }
}
