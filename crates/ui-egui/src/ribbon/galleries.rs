//! The ribbon's galleries: Styles, Style Sets, Table Styles (on the framework `Gallery`) and the
//! Shapes and WordArt grids of the menus (on `TileGrid`). Previews are images from the real engine.

use waraq::behavior::{DisplayOrder, ItemSource};
use waraq::keymap::CommandRef;
use waraq::menu::{Gallery, GalleryFace, GalleryItem, GalleryMore};
use waraq::theme::Mode;
use waraq::ui::contract::overlay::Anchor;
use waraq::ui::contract::{
    ActivateOn, Bind, BodyCx, CollectionEvent, Props as _, SelectMode, Show as _, ShowCollection as _, ShowContainer as _, Trigger,
};
use waraq::ui::list::{ThumbAspect, ThumbSize};
use waraq::ui::menu::{Menu, MenuItem};
use waraq::ui::primitives::textures::Revision;
use waraq::ui::runtime::commands::resolve;
use waraq::ui::runtime::env::Env;
use waraq::ui::tile_grid::{CaptionPlace, GridZoom, Tile, TileGrid};
use egui::{Color32, ColorImage, Pos2, Ui};
use serde_json::json;
use writewaraq_doc::props::CharProps;
use writewaraq_doc::{Block, Document, Paragraph, Table, para_block};

use super::common::{body_gallery, gallery_rows};
use crate::WordApp;
use crate::previews::{SnippetOptions, dim, picture_key, preview_revision, snippet_blocks, style_revision, style_snippet};

/// The basic shapes of Insert › Shapes: tooltip, `insert.shape` kind and the registered icon.
const SHAPE_TILES: [(&str, &str, &str); 9] = [
    ("Rectangle", "rectangle", "shape.rectangle"),
    ("Rounded Rectangle", "roundedRectangle", "shape.roundedRectangle"),
    ("Oval", "ellipse", "shape.ellipse"),
    ("Triangle", "triangle", "shape.triangle"),
    ("Diamond", "diamond", "shape.diamond"),
    ("Line", "line", "shape.line"),
    ("Arrow", "arrow", "shape.arrow"),
    ("Star", "star", "shape.star"),
    ("Heart", "heart", "shape.heart"),
];

/// Shapes per row of the Insert › Shapes grid.
const SHAPE_COLUMNS: usize = 5;
/// WordArt styles per row.
const WORDART_COLUMNS: usize = 4;
/// Style sets shown in the Design tab's gallery, in order.
const STYLE_SETS: [&str; 7] = ["default", "basic", "lines", "shaded", "casual", "centered", "minimalist"];
/// Width of the rendered style sample in page points, the same class as the snippet sizes beside it: the
/// first letters of the sample. The tile scales the picture into its own extent.
const STYLE_TILE_W: f32 = 68.0;

/// The interface mode, read once per gallery.
fn interface_mode(ui: &Ui) -> Mode {
    Env::of(ui).view().mode()
}

/// Makes one tile's image.
type Maker<'a> = Box<dyn Fn() -> ColorImage + 'a>;

/// A transparent 1 px picture, for a tile whose layout produced nothing.
fn blank_image() -> ColorImage {
    ColorImage::filled([1, 1], Color32::TRANSPARENT)
}

/// `img` cut to its left `width` pixels.
fn crop_left(img: &ColorImage, width: usize) -> ColorImage {
    let [w, h] = img.size;
    let keep = width.clamp(1, w.max(1));
    if w == 0 || keep >= w {
        return img.clone();
    }
    let mut pixels = Vec::with_capacity(keep.saturating_mul(h));
    for row in img.pixels.chunks(w) {
        pixels.extend_from_slice(row.get(..keep).unwrap_or(row));
    }
    ColorImage::new([keep, h], pixels)
}

/// The Home strip's picture width: 0.20.12's 68 points, at the medium thumbnail's height (`size.thumb.md`: 34 points
/// in the standard density, 24 in the compact one), since a captioned tile now keeps room for two caption lines
/// (`wrap_names`): the tile is then as tall as 0.20.12's and the Home ribbon as tall as every other tab's. A named size, not a custom one: the gallery
/// measures a custom size but paints it at the medium height, which drew 0.20.14's samples at two thirds of their size.
const STYLE_STRIP_W: u16 = 68;

/// The room kept above and below a sample's letters, in points, so the tile centres the letters themselves.
const STYLE_SAMPLE_PAD: f32 = 2.0;

/// How far a pixel may stray from the paper and still count as paper (antialiasing at the letters' edges).
const PAPER_TOLERANCE: i16 = 24;

/// A Styles gallery tile: the sample letters in style `id`, the first line starting at the tile's edge, over the
/// style's name, which the tile writes under it. The picture is cut to the letters' own height, so the tile centres
/// them as Word does, and is always `STYLE_TILE_W` wide, so every tile draws its sample at the same scale; a large style
/// (Title) shows only the letters that fit whole, never a cut letter.
pub(crate) fn style_tile_image(doc: &Document, id: &str, ppp: f32, dark_page: bool, dark: bool) -> ColorImage {
    // A dark interface shows the samples as Word's dark gallery does: light ink on a dark card, never on a light
    // grey box of dimmed white paper.
    let dark_page = dark_page || dark;
    // Sample letters in the interface's script (`АаБбВвГг` in Russian).
    let mut p = Paragraph::with_text(tl!("AaBbCcDd"), CharProps::default()).styled(id);
    p.props.space_before = Some(0.0);
    p.props.align = Some(writewaraq_doc::Align::Left);
    // Keep hanging indents (bullets) but start the first line at the tile's left edge.
    let first = doc.styles.resolve_para(&p.props).indent_first;
    p.props.indent_left = Some(if first.is_finite() { (-first).max(0.0) } else { 0.0 });
    p.props.borders = None;
    p.props.shading = None;
    // Tall enough for a Title line (28 points and its leading), so no style's letters are cut at the bottom.
    let Some(img) = style_snippet(doc, p, 220.0, 48.0, ppp, 1.0, dark_page) else { return blank_image() };
    fit_sample(&img, (STYLE_TILE_W * ppp).round().max(1.0) as usize, (STYLE_SAMPLE_PAD * ppp).round() as usize)
}

/// Whether `px` differs from `paper` by more than antialiasing does.
fn is_ink(px: Color32, paper: Color32) -> bool {
    let (a, b) = (px.to_array(), paper.to_array());
    a.iter().zip(b.iter()).any(|(x, y)| (i16::from(*x) - i16::from(*y)).abs() > PAPER_TOLERANCE)
}

/// `img` (letters on opaque paper, the paper's colour in its top-left pixel) as a `width`-pixel-wide picture of the
/// rows that carry ink and `pad` paper rows above and below them. When a letter crosses `width`, the picture ends at the
/// last paper column before it and the rest of the width is paper: whole letters only. A picture with no ink is
/// returned cut to `width` as it is.
fn fit_sample(img: &ColorImage, width: usize, pad: usize) -> ColorImage {
    let [w, h] = img.size;
    let Some(&paper) = img.pixels.first() else { return img.clone() };
    let width = width.clamp(1, w.max(1));
    let at = |x: usize, y: usize| img.pixels.get(y * w + x).copied().unwrap_or(paper);
    let row_inked = |y: usize| (0..width).any(|x| is_ink(at(x, y), paper));
    let (Some(top), Some(bottom)) = ((0..h).find(|&y| row_inked(y)), (0..h).rfind(|&y| row_inked(y))) else {
        return crop_left(img, width);
    };
    let column_blank = |x: usize| (top..=bottom).all(|y| !is_ink(at(x, y), paper));
    // The cut: `width` when the column there is paper (or the picture ends), else the last paper column before it.
    let cut = if width >= w || column_blank(width) { width } else { (1..width).rev().find(|&x| column_blank(x)).unwrap_or(width) };
    let (from, to) = (top.saturating_sub(pad), (bottom + pad).min(h.saturating_sub(1)));
    let rows = to - from + 1;
    let mut pixels = Vec::with_capacity(width.saturating_mul(rows));
    for y in from..=to {
        pixels.extend((0..width).map(|x| if x < cut { at(x, y) } else { paper }));
    }
    ColorImage::new([width, rows], pixels)
}

/// A Style Sets tile: a title, a heading and a paragraph in the set `name`.
fn style_set_image(name: &str, ppp: f32, dark: bool) -> ColorImage {
    let mut s = writewaraq_engine::Session::new(Document::new());
    let _ = s.run("design.styleSet", &json!({"name": name}));
    let blocks = vec![
        Block::Para(Paragraph::with_text(crate::i18n::tc("preview", "Title"), CharProps::default()).styled("Title")),
        Block::Para(Paragraph::with_text(tl!("Heading 1"), CharProps::default()).styled("Heading1")),
        Block::Para(Paragraph::with_text(tl!("Body text in a short paragraph to show spacing."), CharProps::default())),
    ];
    let options = SnippetOptions { width: 120.0, height: 110.0, pixels_per_point: ppp * 0.42, margin: 6.0, paper: None, dark: false };
    let Some(mut img) = snippet_blocks(&s.doc, blocks, options) else { return blank_image() };
    if dark {
        dim(&mut img);
    }
    img
}

/// A Table Styles tile: a 5×4 table in `style`.
fn table_style_image(doc: &Document, style: &str, ppp: f32, dark: bool) -> ColorImage {
    let mut tb = Table::new(5, 4, 100.0);
    tb.props.style = Some(style.to_string());
    for row in &mut tb.rows {
        for c in &mut row.cells {
            c.blocks = vec![para_block(Paragraph::with_text(" ", CharProps { size: Some(5.0), ..Default::default() }))];
        }
    }
    let options = SnippetOptions { width: 104.0, height: 70.0, pixels_per_point: ppp * 0.48, margin: 4.0, paper: None, dark: false };
    let Some(mut img) = snippet_blocks(doc, vec![Block::Table(tb), Block::Para(Paragraph::new())], options) else { return blank_image() };
    if dark {
        dim(&mut img);
    }
    img
}

/// Gallery items of `entries` (id, name), each drawn by its maker and keyed by its kind, id and density.
fn image_items<'a>(kind: &str, entries: &[(String, String)], makers: &'a [Maker<'a>], ppp: f32, revision: Revision) -> Vec<GalleryItem<'a, String>> {
    entries
        .iter()
        .zip(makers)
        .map(|((id, name), make)| GalleryItem {
            key: id.clone(),
            label: name.clone().into(),
            face: GalleryFace::image(picture_key(&(kind, id, ppp.to_bits())), revision, &**make),
        })
        .collect()
}

/// What was picked in the Styles gallery's More list.
enum StylesMore {
    Style(String),
    Create,
    Clear,
    Pane,
}

/// The pictures of the More list, kept between passes.
type StylePictures = std::collections::HashMap<u64, egui::TextureHandle>;

/// Styles per row of the More list.
const STYLE_COLUMNS: usize = 5;

/// Where a sample picture of `size` points sits in the tile `tile`: at its own size and proportions, centred, and
/// scaled down (never up, never stretched) only when it would not fit. `style_tile_image` cuts a sample to its
/// letters' height, so the picture is far wider than the tile's 17:12 shape: painted over the whole tile, as 0.20.15's
/// first build did, Normal's letters were drawn more than twice their height.
fn sample_rect(tile: egui::Rect, size: egui::Vec2) -> egui::Rect {
    if size.x <= 0.0 || size.y <= 0.0 || !tile.is_positive() {
        return tile;
    }
    let scale = (tile.width() / size.x).min(tile.height() / size.y).min(1.0);
    egui::Rect::from_center_size(tile.center(), size * scale)
}

/// Word's More list: every quick style in a grid, then Create a Style, Clear Formatting and Apply Styles.
fn styles_more(ui: &mut Ui, cx: &mut BodyCx<'_>, entries: &[(String, String)], makers: &[Maker<'_>], keys: &[u64]) -> Option<StylesMore> {
    let store = egui::Id::new("styles-more-pictures");
    let mut pictures: StylePictures = ui.data_mut(|d| d.get_temp(store)).unwrap_or_default();
    pictures.retain(|key, _| keys.contains(key));
    for (key, make) in keys.iter().zip(makers) {
        pictures.entry(*key).or_insert_with(|| ui.ctx().load_texture(format!("style-more-{key}"), make(), egui::TextureOptions::LINEAR));
    }
    // Each picture with its size in points: the tile draws it at its own proportions, never stretched over the tile.
    let ppp = ui.ctx().pixels_per_point().max(0.01);
    let faces: Vec<(egui::TextureId, egui::Vec2)> =
        keys.iter().map(|key| pictures.get(key).map_or_else(|| (egui::TextureId::default(), egui::Vec2::ZERO), |t| (t.id(), t.size_vec2() / ppp))).collect();
    ui.data_mut(|d| d.insert_temp(store, pictures));
    let tall = waraq::ui::runtime::env::Env::of(ui).tokens.size.thumb.md.round().clamp(1.0, f32::from(u16::MAX)) as u16;
    let out = TileGrid::new(tl!("Styles"))
        .select(SelectMode::None)
        .activate(ActivateOn::Click)
        .card_columns(STYLE_COLUMNS)
        // The Home strip's sample shape (68 points by the medium thumbnail's height), so every sample is drawn at its
        // own size, as in the strip and in Word's list: the 17:12 tile was narrower than a sample and drew it smaller.
        .thumb_size(ThumbSize::Medium)
        .natural_height(true)
        // The whole name in the label size, wrapped onto a second line before it is cut (M8).
        .caption(CaptionPlace::BelowWrapped)
        .show_items(ui, &Indexed(entries.len()), &mut |at, _| {
            let name = entries.get(*at).map(|(_, name)| name.clone()).unwrap_or_default();
            let (texture, size) = faces.get(*at).copied().unwrap_or((egui::TextureId::default(), egui::Vec2::ZERO));
            Tile::new(name).thumb(ThumbAspect::new(STYLE_STRIP_W, tall), move |cx, r| {
                let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                cx.painter.image(texture, sample_rect(r, size), uv, Color32::WHITE);
            })
        });
    let mut chosen = picked(&out.response.events).and_then(|at| entries.get(at)).map(|(id, _)| StylesMore::Style(id.clone()));
    if MenuItem::new(tl!("Create a Style…")).show(ui).ran {
        chosen = Some(StylesMore::Create);
    }
    if MenuItem::new(tl!("Clear Formatting")).show(ui).ran {
        chosen = Some(StylesMore::Clear);
    }
    if MenuItem::new(tl!("Apply Styles…")).show(ui).ran {
        chosen = Some(StylesMore::Pane);
    }
    if chosen.is_some() {
        cx.request_close();
    }
    chosen
}

/// The Home tab's Styles gallery; `current` is the selection's style id. A tile's menu has Update to Match
/// Selection and Modify….
pub(crate) fn styles(ui: &mut Ui, app: &mut WordApp, current: Option<&str>) {
    let mode = interface_mode(ui);
    let dark = mode == Mode::Dark;
    let ppp = ui.ctx().pixels_per_point();
    let revision = style_revision(app, mode);
    let dark_page = app.session.view.dark_mode;
    let entries = app.previews.style_gallery(&app.session.doc, app.session.rev());
    let current = current.unwrap_or("Normal").to_string();
    let picture_revision = (app.session.rev(), dark, dark_page, crate::i18n::current().code());
    let mut from_more: Option<StylesMore> = None;
    let out = {
        let doc = &app.session.doc;
        let makers: Vec<Maker<'_>> =
            entries.iter().map(|(id, _)| Box::new(move || style_tile_image(doc, id, ppp, dark_page, dark)) as Maker<'_>).collect();
        let mut more = |ui: &mut Ui, cx: &mut BodyCx<'_>| {
            let keys: Vec<u64> = entries.iter().map(|(id, _)| picture_key(&(id, ppp.to_bits(), picture_revision))).collect();
            if let Some(chosen) = styles_more(ui, cx, &entries, &makers, &keys) {
                from_more = Some(chosen);
            }
        };
        let items = image_items("style", &entries, &makers, ppp, revision);
        // Each tile shows the sample's first letters at their size, centred in a picture as wide as `STYLE_TILE_W`
        // (68 by 34 points), so the sample is not scaled down, with the style's name under it.
        body_gallery(ui, |ui| {
            // The medium thumbnail is 34 points tall in the standard density and 24 in the compact one (a 1280-point
            // window): the picture keeps its 68-point width in both, so the samples are never scaled down to fit it.
            let tall = waraq::ui::runtime::env::Env::of(ui).tokens.size.thumb.md.round().clamp(1.0, f32::from(u16::MAX));
            Gallery::new(tl!("Styles"), &items, Some(&current))
                .tiles(8, 3)
                .thumb(ThumbSize::Medium)
                .aspect(ThumbAspect::new(STYLE_STRIP_W, tall as u16))
                // The name in the interface's label size under the sample, as 0.20.12 drew it. A long name wraps onto a
                // second line instead of widening every tile: wider tiles cost the Clipboard and Editing words at 150%.
                .caption(CaptionPlace::Below)
                .wrap_names()
                .framed()
                .more(GalleryMore::Body(&mut more))
                .show(ui)
        })
    };
    match from_more {
        Some(StylesMore::Style(id)) => {
            let _ = app.run("para.style", json!({"style": id}));
        }
        Some(StylesMore::Create) => {
            let _ = app.run("ui.dialog", json!({"name": "newStyle"}));
        }
        Some(StylesMore::Clear) => {
            let _ = app.run("format.clear", json!({}));
        }
        Some(StylesMore::Pane) => {
            let _ = app.run("view.stylesPane", json!({"value": true}));
        }
        None => {}
    }
    if let Some(id) = out.picked {
        let _ = app.run("para.style", json!({"style": id}));
    }
    // The menu's target stays in memory until the menu closes, as the gallery's request is made once.
    let menu_id = ui.scope_id().with("style_tile_menu");
    if let Some(request) = out.menu {
        ui.data_mut(|d| d.insert_temp(menu_id, (request.key, request.at)));
    }
    let Some((style, at)) = ui.data(|d| d.get_temp::<(String, Pos2)>(menu_id)) else { return };
    let mut open = true;
    let (mut updated, mut modify) = (false, false);
    let _ =
        Menu::new(tl!("Style")).opened_by(&out.response, Trigger::Manual).anchor(Anchor::Point(at)).open(Bind::bound(&mut open)).show(ui, |ui, _| {
            updated = MenuItem::command(CommandRef::with_params("styles.updateToMatch", json!({"style": style}))).show(ui).ran;
            modify = MenuItem::new(tl!("Modify…")).show(ui).ran;
        });
    if modify {
        let _ = crate::dialogs::style_forms::modify_style(app, &style);
    }
    if !open || updated || modify {
        ui.data_mut(|d| d.remove::<(String, Pos2)>(menu_id));
    }
}

/// The Design tab's style set gallery.
pub(crate) fn style_sets(ui: &mut Ui, app: &mut WordApp) {
    let dark = interface_mode(ui) == Mode::Dark;
    let ppp = ui.ctx().pixels_per_point();
    // The tiles draw a fresh document: no styles hash, but the fonts they are set in are an input.
    let revision = preview_revision(0, writewaraq_fonts::FontDb::global().generation(), crate::i18n::current().code(), false, dark);
    let entries: Vec<(String, String)> = STYLE_SETS.iter().map(|name| ((*name).to_string(), format!("Style set: {name}"))).collect();
    let makers: Vec<Maker<'_>> = entries.iter().map(|(name, _)| Box::new(move || style_set_image(name, ppp, dark)) as Maker<'_>).collect();
    let items = image_items("set", &entries, &makers, ppp, revision);
    // Each tile is a small page (title, heading, paragraph) at the large thumbnail size, about as wide as high as the
    // image `style_set_image` renders, so the title and heading read as they did in the old ribbon. All seven show at
    // full width, so no buttons stand beside them, as in the old ribbon.
    let out = gallery_rows(ui, |ui| {
        Gallery::new(tl!("Style Sets"), &items, None).tiles(7, 4).thumb(ThumbSize::Large).aspect(ThumbAspect::new(12, 11)).spare_buttons().show(ui)
    });
    if let Some(name) = out.and_then(|out| out.picked) {
        let _ = app.run("design.styleSet", json!({"name": name}));
    }
}

/// Table Design's gallery of table styles; a modified table style redraws, as the revision covers the style sheet.
pub(crate) fn table_styles(ui: &mut Ui, app: &mut WordApp) {
    let mode = interface_mode(ui);
    let dark = mode == Mode::Dark;
    let ppp = ui.ctx().pixels_per_point();
    let revision = style_revision(app, mode);
    let mut styles: Vec<(bool, String, String)> = app
        .session
        .doc
        .styles
        .styles
        .iter()
        .filter(|s| s.kind == writewaraq_doc::StyleKind::Table && !s.hidden)
        .map(|s| (s.builtin, s.id.clone(), crate::i18n::style_name(s)))
        .collect();
    styles.sort_by_key(|(builtin, _, _)| *builtin);
    let entries: Vec<(String, String)> = styles.into_iter().map(|(_, id, name)| (id, name)).collect();
    let out = {
        let doc = &app.session.doc;
        let makers: Vec<Maker<'_>> = entries.iter().map(|(id, _)| Box::new(move || table_style_image(doc, id, ppp, dark)) as Maker<'_>).collect();
        let items = image_items("table", &entries, &makers, ppp, revision);
        // Each tile shows a 5×4 table sample at the large thumbnail size in the 3:2 landscape
        // ratio `table_style_image` renders (112×74 pt including margins), matching the sibling
        // `Styles` and `Style Sets` galleries and v0.18.1's ribbon previews.
        gallery_rows(ui, |ui| {
            Gallery::new(tl!("Table Styles"), &items, None).tiles(7, 4).thumb(ThumbSize::Large).aspect(ThumbAspect::new(3, 2)).show(ui)
        })
    };
    if let Some(style) = out.and_then(|out| out.picked) {
        let _ = app.run("table.style", json!({"style": style}));
    }
}

/// Tiles keyed by position.
struct Indexed(usize);

impl DisplayOrder<usize> for Indexed {
    fn len(&self) -> usize {
        self.0
    }

    fn key(&self, at: usize) -> usize {
        at
    }

    fn index_of(&self, key: &usize) -> Option<usize> {
        (*key < self.0).then_some(*key)
    }
}

impl ItemSource<usize> for Indexed {}

/// The position of the tile a grid reports picked this pass.
fn picked(events: &[CollectionEvent<usize, waraq::ui::tile_grid::TilePartEvent>]) -> Option<usize> {
    events.iter().find_map(|event| match event {
        CollectionEvent::Activate(at) => Some(*at),
        _ => None,
    })
}

/// The basic shapes as a grid of icon tiles, each named by its label; a click inserts it. Disabled while
/// `insert.shape` is.
// PLAN: takes the menu body's `cx` (S-L371) beside `ui`; callers are ribbon-w16 (Insert › Shapes).
pub(crate) fn shapes(ui: &mut Ui, cx: &mut BodyCx<'_>, app: &mut WordApp) {
    let enabled = resolve(ui.ctx(), "insert.shape").enabled;
    let out = TileGrid::new(tl!("Shapes"))
        .select(SelectMode::None)
        .activate(ActivateOn::Click)
        .card_columns(SHAPE_COLUMNS)
        // about 33 pt cells, as before the port (#7828): a medium thumbnail at 1.2x.
        .thumb_size(ThumbSize::Medium)
        .zoom(GridZoom::Fixed(1.2))
        // Every shape shows, as in production; the menu's body is the one scroll.
        .natural_height(true)
        .caption(CaptionPlace::None)
        .enabled(enabled)
        .show_items(ui, &Indexed(SHAPE_TILES.len()), &mut |at, _| {
            let (label, _, icon) = SHAPE_TILES.get(*at).copied().unwrap_or(("", "", "shape.rectangle"));
            Tile::new(crate::tl!(label)).icon(crate::icons::spec(icon))
        });
    if let Some((_, kind, _)) = picked(&out.response.events).and_then(|at| SHAPE_TILES.get(at))
        && app.run("insert.shape", json!({"kind": kind})).is_ok()
    {
        cx.request_close();
    }
}

/// Our WordArt styles as a grid of drawn tiles; a pick runs `command` with `{"style": id}`.
// PLAN: takes the menu body's `cx` (S-L371) beside `ui`; callers are ribbon-w15, w16 and w18.
pub(crate) fn wordart(ui: &mut Ui, cx: &mut BodyCx<'_>, app: &mut WordApp, command: &str) {
    let theme = app.session.doc.settings.theme_colors.clone();
    let styles = writewaraq_doc::wordart::ART_STYLES;
    let out = TileGrid::new(tl!("Decorative Text Styles"))
        .select(SelectMode::None)
        .activate(ActivateOn::Click)
        .card_columns(WORDART_COLUMNS)
        .thumb_size(ThumbSize::Small)
        .zoom(GridZoom::Fixed(2.0))
        // Every style shows, as in production; the menu's body is the one scroll.
        .natural_height(true)
        .caption(CaptionPlace::None)
        .show_items(ui, &Indexed(styles.len()), &mut |at, _| {
            let (id, label) = styles.get(*at).copied().unwrap_or(("", ""));
            let theme = &theme;
            Tile::new(crate::tl!(label)).thumb(ThumbAspect::new(10, 9), move |cx, r| crate::wordart_menus::paint_style(cx, r, id, theme))
        });
    if let Some((id, _)) = picked(&out.response.events).and_then(|at| styles.get(at))
        && app.run(command, json!({"style": id})).is_ok()
    {
        cx.request_close();
        // The WordArt's text is selected: the page takes the keyboard so typing replaces it at once (#4061).
        app.canvas.focus_page(ui.ctx());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    /// Relative luminance (WCAG) of an opaque sRGB colour, in `0.0..=1.0`.
    fn rel_luma(c: Color32) -> f64 {
        let [r, g, b, _] = c.to_srgba_unmultiplied();
        let lin = |u: u8| {
            let s = f64::from(u) / 255.0;
            if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
    }

    /// WCAG contrast ratio between two opaque colours.
    fn contrast_ratio(a: Color32, b: Color32) -> f64 {
        let (la, lb) = (rel_luma(a), rel_luma(b));
        let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
        (hi + 0.05) / (lo + 0.05)
    }

    /// The background paper pixel: the most frequent colour in the tile.
    fn paper_color(img: &ColorImage) -> Color32 {
        let mut counts = std::collections::HashMap::<Color32, usize>::new();
        for &px in &img.pixels {
            *counts.entry(px).or_insert(0) += 1;
        }
        counts.into_iter().max_by_key(|&(_, n)| n).expect("non-empty tile").0
    }

    /// #7309: Styles gallery tiles keep opaque paper in light and dark modes (dimmed in dark mode,
    /// matching #663 and sibling galleries) so dark style ink remains legible, and leave Switch
    /// Modes' dark page untouched by interface dimming.
    #[test]
    fn style_tile_keeps_opaque_paper_and_legible_contrast_in_dark_mode() {
        let doc = Document::new();
        let light = style_tile_image(&doc, "Normal", 1.0, false, false);
        let dark = style_tile_image(&doc, "Normal", 1.0, false, true);
        let dark_page_light_ui = style_tile_image(&doc, "Normal", 1.0, true, false);
        let dark_page_dark_ui = style_tile_image(&doc, "Normal", 1.0, true, true);

        assert!(light.pixels.iter().all(|p| p.a() == 255), "light-mode style tile keeps opaque paper");
        assert!(dark.pixels.iter().all(|p| p.a() == 255), "dark-mode style tile keeps opaque paper (not a translucent veil)");
        assert!(dark_page_dark_ui.pixels.iter().all(|p| p.a() == 255), "dark-page style tile stays opaque");

        let lightest = |img: &ColorImage| img.pixels.iter().copied().max_by(|a, b| rel_luma(*a).total_cmp(&rel_luma(*b))).expect("non-empty tile");
        let darkest = |img: &ColorImage| img.pixels.iter().copied().min_by(|a, b| rel_luma(*a).total_cmp(&rel_luma(*b))).expect("non-empty tile");

        let light_paper = paper_color(&light);
        let light_ink = darkest(&light);
        let dark_paper = paper_color(&dark);
        let dark_page_paper = paper_color(&dark_page_dark_ui);
        let dark_page_ink = lightest(&dark_page_dark_ui);

        let dark_ink = lightest(&dark);
        assert!(rel_luma(dark_paper) < 0.2, "dark mode shows the samples on a dark card, not a light grey box");
        assert!(rel_luma(dark_ink) > rel_luma(dark_paper), "dark-mode tile ink is light on the dark card");
        assert!(
            contrast_ratio(light_paper, light_ink) >= 4.5,
            "light-mode Normal tile needs >= 4.5:1 contrast (got {:.2}:1)",
            contrast_ratio(light_paper, light_ink)
        );
        assert!(
            contrast_ratio(dark_paper, dark_ink) >= 4.5,
            "dark-mode Normal tile needs >= 4.5:1 contrast (got {:.2}:1)",
            contrast_ratio(dark_paper, dark_ink)
        );
        assert_eq!(dark_page_light_ui.pixels, dark_page_dark_ui.pixels, "Switch Modes' dark page is not dimmed again by dark mode");
        assert_eq!(dark.pixels, dark_page_dark_ui.pixels, "a dark interface draws the samples as the dark page does");
        assert!(rel_luma(dark_page_ink) > rel_luma(dark_page_paper), "Switch Modes renders light ink onto the dark page");
        assert!(
            contrast_ratio(dark_page_paper, dark_page_ink) >= 4.5,
            "dark-page Normal tile needs >= 4.5:1 contrast (got {:.2}:1)",
            contrast_ratio(dark_page_paper, dark_page_ink)
        );
    }

    /// 0.20.15: the Title sample was cut through a letter («AaBbC» with half a C) at the tile's edge. Its picture is the
    /// tile's width and ends in paper after the last whole letter; it is cut to the letters' height, centred by the tile.
    #[test]
    fn the_title_sample_shows_whole_letters_only() {
        let doc = Document::new();
        for ppp in [1.0_f32, 1.25, 1.5] {
            let img = style_tile_image(&doc, "Title", ppp, false, false);
            let [w, h] = img.size;
            assert_eq!(w, (STYLE_TILE_W * ppp).round() as usize, "at {ppp}: the sample is the tile's width");
            let paper = img.pixels[0];
            let inked: Vec<bool> = (0..w).map(|x| (0..h).any(|y| is_ink(img.pixels[y * w + x], paper))).collect();
            let last = inked.iter().rposition(|&i| i).expect("the Title sample has letters");
            assert!(last + 2 < w, "at {ppp}: a letter runs into the tile's edge (ink up to column {last} of {w})");
            assert!(last as f32 > 36.0 * ppp, "at {ppp}: the Title sample shows too few letters (ink up to column {last})");
            let normal = style_tile_image(&doc, "Normal", ppp, false, false);
            assert!(normal.size[1] < h, "at {ppp}: Normal's picture ({}) is cut to its letters, under Title's ({h})", normal.size[1]);
            assert!((normal.size[1] as f32) < 16.0 * ppp, "at {ppp}: Normal's picture is {} pixels tall: not cut to its letters", normal.size[1]);
        }
    }

    /// #2: a style whose hanging indent is larger than its left indent previewed with its first line
    /// starting off the tile's left edge; the first line now starts at the edge.
    // PLAN: the sheet puts this test in previews/tests.rs; `ribbon::galleries` is private to `ribbon`, so
    // it lives beside the maker.
    #[test]
    fn a_hanging_indent_style_previews_from_the_tile_edge() {
        let mut doc = Document::new();
        let mut style =
            writewaraq_doc::styles::Style { id: "Hanging".into(), name: "Hanging".into(), quick: true, priority: Some(0), ..Default::default() };
        style.para.indent_left = Some(0.0);
        style.para.indent_first = Some(-36.0);
        Arc::make_mut(&mut doc.styles).upsert(style);
        let preview = style_tile_image(&doc, "Hanging", 1.0, false, false);
        let [w, h] = preview.size;
        let inked: Vec<bool> = (0..w).map(|x| (0..h).any(|y| preview.pixels.get(y * w + x).is_some_and(|p| p.a() > 0 && p.r() < 160))).collect();
        let first = inked.iter().position(|&i| i).expect("the preview has text");
        let last = inked.iter().rposition(|&i| i).unwrap_or(first);
        // "AaBbCcDd" begins at the left margin (1 point) and is whole: it is about 60 points wide.
        assert!(first < 6, "the first line starts off the tile's left edge (ink from column {first})");
        assert!(last - first > 40, "the first line is cut off by the tile's left edge (ink {first}..{last})");
    }
}
