//! The Header & Footer tab, shown while a header or footer is being edited, as in Word.

use waraq::behavior::IconId;
use waraq::keymap::CommandRef;
use waraq::menu::{RibbonGroup, RibbonRow};
use waraq::ui::buttons::{Arrangement, Button};
use waraq::ui::choice::Checkbox;
use waraq::ui::contract::{Bind, Gap, Props as _, Show as _, ShowContainer as _};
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

pub(super) fn header_footer(row: &mut RibbonRow<'_>, app: &mut WordApp) {
    header_footer_group(row);
    row.group(RibbonGroup::new("hf.options", tl!("Options"), IconId::new("header").into()), |ui| {
        let first = writewaraq_engine::cmd::page::sect(&app.session).title_page;
        let odd_even = app.session.doc.settings.even_odd_headers;
        Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
            option(ui, app, tl!("Different First Page"), "layout.differentFirstPage", first);
            option(ui, app, tl!("Different Odd & Even Pages"), "layout.differentOddEven", odd_even);
            Button::command(CommandRef::new("layout.linkToPrevious")).show(ui);
        });
    });
    row.group(RibbonGroup::new("hf.close", tl!("Close"), IconId::new("closeOutline").into()), |ui| {
        Button::command(CommandRef::new("insert.closeHeader"))
            .label(tl!("Close Header\nand Footer").to_string())
            .icon(crate::icons::spec("closeOutline"))
            .arrangement(Arrangement::Stacked)
            .show(ui);
    });
}
