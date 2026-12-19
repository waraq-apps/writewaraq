//! The Waraq family's shared icon set (`waraq-icons`) as value glyphs.
//!
//! The framework's SVG set draws white shapes and tints them, so a coloured icon with gradients cannot go
//! through it. A shared icon is rasterised here from the set's own SVG text (the size, theme and layout
//! direction decide which file) and painted as a picture. Only the commands in [`MAP`] use it; every other
//! command keeps the app's own drawing until the set has an icon for it.

use std::collections::HashMap;

use waraq::svg::tree::draw::{resvg, tiny_skia};
use waraq::ui::primitives::Glyph;
use waraq::ui::style::{UiTokens, rgba_color};
use egui::{Color32, ColorImage, Context, Painter, Rect, TextureHandle, TextureOptions};

/// One shared icon, by id.
#[derive(waraq::ui::contract::MemoProps)]
pub(crate) struct Shared {
    id: &'static str,
}

/// The shared ids this app draws, one value glyph each.
pub(super) static SHARED: &[Shared] = &[
    Shared { id: "painter" },
    Shared { id: "grow" },
    Shared { id: "shrink" },
    Shared { id: "case" },
    Shared { id: "phonetic" },
    Shared { id: "strike" },
    Shared { id: "subscript" },
    Shared { id: "superscript" },
    Shared { id: "charborder" },
    Shared { id: "enclose" },
    Shared { id: "effects" },
    Shared { id: "outline" },
    Shared { id: "multilevel" },
    Shared { id: "pilcrow" },
    Shared { id: "text_ltr" },
    Shared { id: "text_rtl" },
    Shared { id: "line_spacing" },
    Shared { id: "borders" },
    Shared { id: "styles" },
    Shared { id: "replace" },
    Shared { id: "select" },
    Shared { id: "size" },
    Shared { id: "cover_page" },
    Shared { id: "page_break" },
    Shared { id: "canvas" },
    Shared { id: "icons" },
    Shared { id: "smart_art" },
    Shared { id: "cross_ref" },
    Shared { id: "quick_parts" },
    Shared { id: "word_art" },
    Shared { id: "drop_cap" },
    Shared { id: "signature" },
    Shared { id: "date_time" },
    Shared { id: "object" },
    Shared { id: "symbol" },
    Shared { id: "position" },
    Shared { id: "header" },
    Shared { id: "footer" },
    Shared { id: "page_number" },
    Shared { id: "align" },
    Shared { id: "text_direction" },
    Shared { id: "margins" },
    Shared { id: "orientation" },
    Shared { id: "breaks" },
    Shared { id: "line_numbers" },
    Shared { id: "hyphenation" },
    Shared { id: "fit_one_page" },
    Shared { id: "bring_forward" },
    Shared { id: "send_backward" },
    Shared { id: "selection_pane" },
    Shared { id: "wrap_text" },
    Shared { id: "rotate" },
    Shared { id: "group" },
    Shared { id: "align_center" },
    Shared { id: "align_end" },
    Shared { id: "align_start" },
    Shared { id: "bold" },
    Shared { id: "bookmark" },
    Shared { id: "bullets" },
    Shared { id: "chart" },
    Shared { id: "check" },
    Shared { id: "clear_format" },
    Shared { id: "close" },
    Shared { id: "columns" },
    Shared { id: "comment" },
    Shared { id: "copy" },
    Shared { id: "cut" },
    Shared { id: "find" },
    Shared { id: "delete" },
    Shared { id: "edit" },
    Shared { id: "eye" },
    Shared { id: "history" },
    Shared { id: "lock" },
    Shared { id: "refresh" },
    Shared { id: "settings" },
    Shared { id: "upload" },
    Shared { id: "font_color" },
    Shared { id: "highlight" },
    Shared { id: "home" },
    Shared { id: "indent" },
    Shared { id: "info" },
    Shared { id: "italic" },
    Shared { id: "justify" },
    Shared { id: "link" },
    Shared { id: "new" },
    Shared { id: "numbering" },
    Shared { id: "open" },
    Shared { id: "outdent" },
    Shared { id: "paste" },
    Shared { id: "picture" },
    Shared { id: "print" },
    Shared { id: "redo" },
    Shared { id: "save" },
    Shared { id: "shape" },
    Shared { id: "share" },
    Shared { id: "sort" },
    Shared { id: "spelling" },
    Shared { id: "table" },
    Shared { id: "textbox" },
    Shared { id: "underline" },
    Shared { id: "undo" },
    Shared { id: "warning" },
    Shared { id: "zoom_in" },
    Shared { id: "zoom_out" },
];

/// The app's icon name -> the shared id. `alignLeft` is the logical start: it is already the right edge in an
/// Arabic window, and the set mirrors `align_start` itself under right-to-left.
pub(super) static MAP: &[(&str, &str)] = &[
    ("painter", "painter"),
    ("grow", "grow"),
    ("shrink", "shrink"),
    ("case", "case"),
    ("phonetic", "phonetic"),
    ("strike", "strike"),
    ("subscript", "subscript"),
    ("superscript", "superscript"),
    ("charborder", "charborder"),
    ("enclose", "enclose"),
    ("effects", "effects"),
    ("outline", "outline"),
    ("multilevel", "multilevel"),
    ("pilcrow", "pilcrow"),
    ("textLtr", "text_ltr"),
    ("textRtl", "text_rtl"),
    ("lineSpacing", "line_spacing"),
    ("borders", "borders"),
    ("styles", "styles"),
    ("replace", "replace"),
    ("select", "select"),
    ("size", "size"),
    ("coverPage", "cover_page"),
    ("pageBreak", "page_break"),
    ("canvas", "canvas"),
    ("icons", "icons"),
    ("smartArt", "smart_art"),
    ("crossRef", "cross_ref"),
    ("quickParts", "quick_parts"),
    ("wordArt", "word_art"),
    ("dropCap", "drop_cap"),
    ("signature", "signature"),
    ("dateTime", "date_time"),
    ("object", "object"),
    ("symbol", "symbol"),
    ("position", "position"),
    ("header", "header"),
    ("footer", "footer"),
    ("pageNumber", "page_number"),
    ("align", "align"),
    ("textDirection", "text_direction"),
    ("margins", "margins"),
    ("orientation", "orientation"),
    ("breaks", "breaks"),
    ("lineNumbers", "line_numbers"),
    ("hyphenation", "hyphenation"),
    ("fitOnePage", "fit_one_page"),
    ("bringForward", "bring_forward"),
    ("sendBackward", "send_backward"),
    ("selectionPane", "selection_pane"),
    ("wrapText", "wrap_text"),
    ("rotate", "rotate"),
    ("group", "group"),
    ("alignCenter", "align_center"),
    ("blockAuthors", "lock"),
    ("deleteComment", "delete"),
    ("deleteTable", "delete"),
    ("editRecipients", "edit"),
    ("export", "upload"),
    ("options", "settings"),
    ("preview", "eye"),
    ("recover", "history"),
    ("restrict", "lock"),
    ("update", "refresh"),
    ("updateTable", "refresh"),
    ("alignLeft", "align_start"),
    ("alignRight", "align_end"),
    ("blankPage", "new"),
    ("bold", "bold"),
    ("bookmark", "bookmark"),
    ("bullets", "bullets"),
    ("chart", "chart"),
    ("check", "check"),
    ("clear", "clear_format"),
    ("close", "close"),
    ("closeOutline", "close"),
    ("columns", "columns"),
    ("comment", "comment"),
    ("copy", "copy"),
    ("cut", "cut"),
    ("find", "find"),
    ("fontMissing", "warning"),
    ("fontcolor", "font_color"),
    ("highlight", "highlight"),
    ("homeFolder", "home"),
    ("indent", "indent"),
    ("info", "info"),
    ("italic", "italic"),
    ("justify", "justify"),
    ("link", "link"),
    ("minus", "zoom_out"),
    ("newComment", "comment"),
    ("numbering", "numbering"),
    ("open", "open"),
    ("outdent", "outdent"),
    ("paste", "paste"),
    ("picture", "picture"),
    ("plus", "zoom_in"),
    ("print", "print"),
    ("redo", "redo"),
    ("save", "save"),
    ("search", "find"),
    ("shapes", "shape"),
    ("share", "share"),
    ("sort", "sort"),
    ("spelling", "spelling"),
    ("table", "table"),
    ("textBox", "textbox"),
    ("underline", "underline"),
    ("undo", "undo"),
    ("zoomIn", "zoom_in"),
    ("zoomOut", "zoom_out"),
];

/// The glyph the app's icon `name` is drawn with, when the shared set has it.
pub(super) fn find(name: &str) -> Option<&'static Shared> {
    // `writewaraq.save` is the app's own registry name of `save`.
    let name = name.strip_prefix("writewaraq.").unwrap_or(name);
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
    fn paint(&self, painter: &Painter, tokens: &UiTokens, rect: Rect, color: Color32, mirrored: bool) {
        let ctx = painter.ctx();
        let dark = ctx.global_style().visuals.dark_mode;
        let side = rect.width().min(rect.height());
        let square = Rect::from_center_size(rect.center(), egui::vec2(side, side));
        // A disabled button passes `text.disabled` as `color`; a picture can only show that by fading.
        let tint = if color == rgba_color(tokens.color.text.disabled) { Color32::from_white_alpha(102) } else { Color32::WHITE };
        if let Some(texture) = self.texture(ctx, square, dark, mirrored) {
            painter.image(texture.id(), square, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), tint);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many icons named in the source the shared set still lacks.
    const LEGACY_LIMIT: usize = 145;

    /// Every mapped command has a shared glyph, and every shared id exists in the set.
    #[test]
    fn every_mapped_id_resolves_in_the_set() {
        for (own, id) in MAP {
            assert!(find(own).is_some(), "{own} has no glyph");
            assert!(waraq_icons::info(id).is_some(), "{id} is not in waraq-icons");
        }
    }

    /// Buttons get their icons from [`super::spec`] (or `for_command`), which look here first. `IconId::new` and
    /// `icons::id` draw the app's old SVG even when the set has the icon, so no button may use them.
    #[test]
    fn no_button_bypasses_the_shared_set() {
        fn scan(dir: &std::path::Path, bad: &mut Vec<String>, legacy: &mut std::collections::BTreeSet<String>) {
            for path in std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()) {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_owned();
                if path.is_dir() {
                    if name != "icons" {
                        scan(&path, bad, legacy);
                    }
                } else if name.ends_with(".rs") && name != "icons.rs" && name != "tests.rs" {
                    let text = std::fs::read_to_string(&path).unwrap_or_default();
                    if text.contains(concat!("IconId::new", "(")) || text.contains(concat!(".icon(crate::icons::id", "(")) {
                        bad.push(path.display().to_string());
                    }
                    for part in text.split("icons::spec(\"").skip(1) {
                        let icon = part.split('"').next().unwrap_or_default();
                        if find(icon).is_none() && !crate::icons::glyphs::ICONS.iter().any(|g| g.0 == icon) {
                            legacy.insert(icon.to_owned());
                        }
                    }
                }
            }
        }
        let (mut bad, mut legacy) = (Vec::new(), std::collections::BTreeSet::new());
        scan(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut bad, &mut legacy);
        assert!(bad.is_empty(), "these files draw old SVG icons directly, use icons::spec: {bad:?}");
        println!("legacy icons still used by name: {} {legacy:?}", legacy.len());
        // Only goes down, as the shared set gains icons.
        assert!(legacy.len() <= LEGACY_LIMIT, "{} legacy icons, limit {LEGACY_LIMIT}: {legacy:?}", legacy.len());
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
