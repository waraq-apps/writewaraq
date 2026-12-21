use super::common::menu_button;
use super::{WordApp, json};
use crate::colors::Target;
use waraq::keymap::CommandRef;
use waraq::menu::{RibbonGroup, RibbonRow};
use waraq::ui::buttons::{Arrangement, Button};
use waraq::ui::contract::{Gap, Props as _, Show as _, ShowContainer as _};
use waraq::ui::display::Divider;
use waraq::ui::layout_components::Stack;
use waraq::ui::menu::MenuItem;

pub(super) fn design(row: &mut RibbonRow<'_>, app: &mut WordApp) {
    row.group(RibbonGroup::new("Themes", crate::tl!("Themes"), crate::icons::spec("themes").into()), |ui| {
        menu_button(
            ui,
            Button::new(crate::tl!("Themes")).icon(crate::icons::spec("themes")).tooltip(crate::tl!("Themes")).arrangement(Arrangement::Stacked),
            crate::tl!("Themes"),
            Some("design.theme"),
            |ui, _| {
                for (name, ..) in writewaraq_engine::cmd::design::THEMES {
                    MenuItem::command(CommandRef::with_params("design.theme", json!({"name": name}))).label(crate::tl!(name)).show(ui);
                }
            },
        );
    });
    row.group(RibbonGroup::new("Document Formatting", crate::tl!("Document Formatting"), crate::icons::spec("colors").into()), |ui| {
        super::galleries::style_sets(ui, app);
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            menu_button(
                ui,
                Button::new(crate::tl!("Colors")).icon(crate::icons::spec("colors")).tooltip(crate::tl!("Theme Colors")),
                crate::tl!("Theme Colors"),
                Some("design.themeColors"),
                |ui, _| {
                    for (name, ..) in writewaraq_engine::cmd::design::THEMES {
                        MenuItem::command(CommandRef::with_params("design.themeColors", json!({"name": name}))).label(crate::tl!(name)).show(ui);
                    }
                },
            );
            menu_button(
                ui,
                Button::new(crate::tl!("Fonts")).icon(crate::icons::spec("fonts")).tooltip(crate::tl!("Theme Fonts")),
                crate::tl!("Theme Fonts"),
                Some("design.themeFonts"),
                |ui, _| {
                    for (name, h, b, _) in writewaraq_engine::cmd::design::THEMES {
                        let label = format!("{}: {h} / {b}", crate::tl!(name));
                        MenuItem::command(CommandRef::with_params("design.themeFonts", json!({"heading": h, "body": b}))).label(label).show(ui);
                    }
                },
            );
        });
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            menu_button(
                ui,
                Button::new(crate::tl!("Paragraph Spacing")).icon(crate::icons::spec("paraSpacing")).tooltip(crate::tl!("Paragraph Spacing")),
                crate::tl!("Paragraph Spacing"),
                Some("design.paragraphSpacing"),
                |ui, _| {
                    for (l, v) in [
                        ("Default", "default"),
                        ("No Paragraph Space", "none"),
                        ("Compact", "compact"),
                        ("Tight", "tight"),
                        ("Open", "open"),
                        ("Relaxed", "relaxed"),
                        ("Double", "double"),
                    ] {
                        // "Open" here is roomy spacing, not the file verb: only a `spacing` row
                        // translates it, else it stays English.
                        let label = if l == "Open" { crate::i18n::get("spacing", l).unwrap_or(l) } else { crate::tl!(l) };
                        MenuItem::command(CommandRef::with_params("design.paragraphSpacing", json!({"value": v}))).label(label).show(ui);
                    }
                },
            );
            Button::command(CommandRef::with_params("design.effects", json!({})))
                .label(crate::tl!("Effects"))
                .icon(crate::icons::spec("effectsDesign"))
                .show(ui);
            Button::command(CommandRef::with_params("design.setDefault", json!({})))
                .label(crate::tl!("Set as Default"))
                .icon(crate::icons::spec("setDefault"))
                .show(ui);
        });
    });
    row.group(RibbonGroup::new("Page Background", crate::tl!("Page Background"), crate::icons::spec("pageColor").into()), |ui| {
        menu_button(
            ui,
            Button::new(crate::tl!("Watermark"))
                .icon(crate::icons::spec("watermark"))
                .tooltip(crate::tl!("Watermark"))
                .arrangement(Arrangement::Stacked),
            crate::tl!("Watermark"),
            Some("design.watermark"),
            |ui, cx| {
                watermark_gallery(ui, cx, app);
                Divider::horizontal().show(ui);
                MenuItem::command(CommandRef::with_params("ui.dialog", json!({"name": "watermark"}))).label(crate::tl!("Custom Watermark…")).show(ui);
                MenuItem::command(CommandRef::with_params("design.watermark", json!({"remove": true})))
                    .label(crate::tl!("Remove Watermark"))
                    .show(ui);
            },
        );
        menu_button(
            ui,
            Button::new(crate::tl!("Page\nColor")).icon(crate::icons::spec("pageColor")).tooltip(crate::tl!("Page Color")).arrangement(Arrangement::Stacked),
            crate::tl!("Page Color"),
            Some("design.pageColor"),
            |ui, _| {
                MenuItem::command(CommandRef::with_params("design.pageColor", json!({"color": null}))).label(crate::tl!("No Color")).show(ui);
                let _ = crate::colors::menu(ui, app, Target::cmd("design.pageColor"));
            },
        );
        Button::command(CommandRef::with_params("design.pageBorders", json!({})))
            .label(crate::tl!("Page\nBorders"))
            .icon(crate::icons::spec("pageBorders"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
    });
}

/// Word's built-in watermarks under its headings: (heading, the texts).
const WATERMARKS: [(&str, [&str; 2]); 3] =
    [("Confidential", ["CONFIDENTIAL", "DO NOT COPY"]), ("Disclaimers", ["DRAFT", "SAMPLE"]), ("Urgent", ["ASAP", "URGENT"])];

/// The Watermark drop-down's gallery, as Word's: each watermark on a small page, under its heading.
fn watermark_gallery(ui: &mut egui::Ui, cx: &mut waraq::ui::contract::BodyCx<'_>, app: &mut WordApp) {
    use waraq::ui::contract::{ActivateOn, CollectionEvent, SelectMode, ShowCollection as _};
    use waraq::ui::list::{ThumbAspect, ThumbSize};
    use waraq::ui::tile_grid::{CaptionPlace, Tile, TileGrid};
    for (heading, texts) in &WATERMARKS {
        MenuItem::heading(crate::tl!(heading).to_string()).show(ui);
        let source = waraq::behavior::keyed(texts, |text| *text);
        let out = ui
            .push_id(heading, |ui| {
                TileGrid::new(crate::tl!(heading).to_string())
                    .caption(CaptionPlace::None)
                    .select(SelectMode::None)
                    .activate(ActivateOn::Click)
                    .card_columns(4)
                    .thumb_size(ThumbSize::Medium)
                    // One row each, all shown; the menu's body is the one scroll.
                    .natural_height(true)
                    .show_items(ui, &source, &mut |text, _| {
                        let text: &'static str = text;
                        let shown = crate::tl!(text).to_string();
                        Tile::new(shown.clone()).thumb(ThumbAspect::new(3, 4), move |cx, r| paint_watermark_page(cx, r, &shown))
                    })
            })
            .inner;
        for event in &out.response.events {
            if let CollectionEvent::Activate(text) = event {
                let _ = app.run("design.watermark", json!({"text": text}));
                cx.request_close();
            }
        }
    }
}

/// A Watermark picture: a small page with grey text lines and the watermark's word across it.
fn paint_watermark_page(cx: &waraq::ui::primitives::ContentPainterCx<'_>, r: egui::Rect, text: &str) {
    use waraq::ui::primitives::{HAlign, TextRun};
    let ink = cx.ink();
    let hair = 1.0 / cx.painter.ctx().pixels_per_point();
    let page = r.shrink(r.width() * 0.06);
    cx.painter.rect_filled(page, 0.0, ink.gamma_multiply(0.06));
    cx.painter.rect_stroke(page, 0.0, egui::Stroke::new(hair, ink.gamma_multiply(0.4)), egui::StrokeKind::Inside);
    let body = page.shrink(page.width() * 0.14);
    let lines = 9;
    let pitch = body.height() / lines as f32;
    let line = egui::Stroke::new(hair.max(pitch * 0.25), ink.gamma_multiply(0.22));
    for i in 0..lines {
        let y = body.top() + pitch * (i as f32 + 0.5);
        cx.painter.line_segment([egui::pos2(body.left(), y), egui::pos2(body.right(), y)], line);
    }
    // The watermark's word over the faint text, as the real one sits behind the document's text.
    let band = egui::Rect::from_center_size(page.center(), egui::vec2(page.width(), page.height() * 0.3));
    cx.with_draw(|d| {
        d.text(
            band,
            &TextRun::new(text).role(waraq::theme::TypeRole::Caption).align(HAlign::Center),
        );
    });
}
