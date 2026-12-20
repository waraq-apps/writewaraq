//! The Header & Footer tab, shown while a header or footer is being edited, as in Word.

use waraq::keymap::CommandRef;
use waraq::menu::{RibbonGroup, RibbonRow};
use waraq::ui::buttons::{Arrangement, Button};
use waraq::ui::choice::Checkbox;
use waraq::ui::contract::{Bind, Gap, Props as _, Show as _, ShowContainer as _};
use waraq::ui::display::Text;
use waraq::ui::runtime::env::UnitKind;
use waraq::ui::text::NumberField;

use crate::undo_marks::apply_edits;
use waraq::ui::layout_components::Stack;
use egui::Ui;
use serde_json::json;

use super::insert::header_footer_group;
use crate::WordApp;

/// One option box: on while `on`, and a click runs `id` with the new value.
fn option(ui: &mut Ui, app: &mut WordApp, label: &str, id: &str, on: bool) {
    let out = Checkbox::new(Bind::given(on)).label(label.to_string()).show(ui);
    if out.response.clicked() {
        let _ = app.run(id, json!({"value": !on}));
        app.canvas.focus_page(ui.ctx());
    }
}

/// The header's or footer's distance from the page's edge.
fn distance(ui: &mut Ui, app: &mut WordApp, label: &str, key: &str, now: f32) {
    let mut value = Some(f64::from(now));
    Text::new(label.to_string()).show(ui);
    let field = NumberField::new(label.to_string(), Bind::bound(&mut value)).step_arrows(waraq::ui::text::StepArrows::Trailing).unit_kind(UnitKind::Points).range(0.0..=300.0).step(3.0);
    let out = field.show(ui);
    apply_edits(app, out.edit.events, |app, v: Option<f64>| {
        if let Some(pt) = v {
            let _ = app.run("hf.position", json!({key: pt}));
        }
    });
}

pub(super) fn header_footer(row: &mut RibbonRow<'_>, app: &mut WordApp) {
    header_footer_group(row);
    row.group(RibbonGroup::new("hf.insert", tl!("Insert"), crate::icons::spec("header").into()), |ui| {
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            Button::command(CommandRef::new("insert.dateTime")).show(ui);
            Button::command(CommandRef::new("insert.picture")).show(ui);
        });
    });
    row.group(RibbonGroup::new("hf.navigation", tl!("Navigation"), crate::icons::spec("header").into()), |ui| {
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            Button::command(CommandRef::new("insert.editHeader")).label(tl!("Go to Header").to_string()).show(ui);
            Button::command(CommandRef::new("insert.editFooter")).label(tl!("Go to Footer").to_string()).show(ui);
        });
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            Button::command(CommandRef::new("hf.previous")).show(ui);
            Button::command(CommandRef::new("hf.next")).show(ui);
        });
    });
    row.group(RibbonGroup::new("hf.position", tl!("Position"), crate::icons::spec("header").into()), |ui| {
        let sect = writewaraq_engine::cmd::page::sect(&app.session);
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            distance(ui, app, tl!("Header from Top"), "header", sect.header);
            distance(ui, app, tl!("Footer from Bottom"), "footer", sect.footer);
        });
    });
    row.group(RibbonGroup::new("hf.options", tl!("Options"), crate::icons::spec("header").into()), |ui| {
        let first = writewaraq_engine::cmd::page::sect(&app.session).title_page;
        let odd_even = app.session.doc.settings.even_odd_headers;
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            option(ui, app, tl!("Different First Page"), "layout.differentFirstPage", first);
            option(ui, app, tl!("Different Odd & Even Pages"), "layout.differentOddEven", odd_even);
            Button::command(CommandRef::new("layout.linkToPrevious")).show(ui);
        });
    });
    row.group(RibbonGroup::new("hf.close", tl!("Close"), crate::icons::spec("closeOutline").into()), |ui| {
        Button::command(CommandRef::new("insert.closeHeader"))
            .label(tl!("Close Header\nand Footer").to_string())
            .icon(crate::icons::spec("closeOutline"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
    });
}
