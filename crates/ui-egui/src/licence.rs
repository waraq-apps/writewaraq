//! The Waraq licence lock (`waraq-licence`): the same lock as PDFWaraq. The owner plan never locks; a trial, 6-month or
//! 1-year plan that has ended leaves the program read-only. The gate is started by the desktop app only
//! ([`WordApp::with_licence`]); a window without one (tests, the web) is not locked.

use waraq_licence::Config;
use waraq_licence::ui::{Access, AppName, Gate, Lang};

use crate::WordApp;

pub(crate) fn ui_lang() -> Lang {
    if crate::i18n::current().code() == "ar" { Lang::Ar } else { Lang::En }
}

/// Whether read-only mode refuses command `id`. Open, Print and Export PDF stay; Save and Save As are
/// rationed by [`WordApp::licence_allows_save`]; every other export, rename and change is refused.
pub(crate) fn refuses(app: &WordApp, id: &str) -> bool {
    if app.licence_can_edit() {
        return false;
    }
    match id {
        "file.save" | "file.saveAs" | "file.exportPdf" | "file.print" | "file.printPdf" | "file.open" | "file.close" => false,
        _ if id.starts_with("file.save") || id.starts_with("file.export") || id.starts_with("file.rename") => true,
        _ => app.session.registry.get(id).is_some_and(|spec| spec.mutates),
    }
}

impl WordApp {
    /// Locks this window the way PDFWaraq is locked: sign-in by e-mail code, the plan Aaref set on waraqapps.com.
    #[must_use]
    pub fn with_licence(mut self, icon: Option<(Vec<u8>, u32, u32)>) -> Self {
        let mut name = AppName::new("WriteWaraq", "مستندات ورق");
        if let Some((rgba, width, height)) = icon {
            name = name.with_icon(rgba, width, height);
        }
        self.licence = Some(Gate::start(Config::new("write", env!("CARGO_PKG_VERSION")), name));
        self
    }

    /// True when the licence screen drew this frame in place of the program.
    pub(crate) fn licence_blocks_frame(&mut self, ui: &mut egui::Ui) -> bool {
        let lang = ui_lang();
        self.licence.as_mut().is_some_and(|gate| gate.show(ui, lang) == Access::Blocked)
    }

    /// Whether the licence lets the person edit and save; true without a gate.
    pub(crate) fn licence_can_edit(&self) -> bool {
        self.licence.as_ref().is_none_or(Gate::can_edit)
    }

    /// One last save of each open document once the licence has ended. `writes` says the command has a
    /// file to write now; a Save that only asks for a file name does not use the last save up. A refusal
    /// shows the licence card again.
    pub(crate) fn licence_allows_save(&mut self, writes: bool) -> bool {
        let doc = format!("window-{:?}", self.windows.shown);
        let Some(gate) = self.licence.as_mut() else { return true };
        let allowed = if writes { gate.may_save(&doc) } else { !gate.last_save_used(&doc) };
        if !allowed {
            gate.show_expired_card();
        }
        allowed
    }

    /// `" (غير مرخّص)"` for window titles while read-only, else empty.
    pub(crate) fn licence_title_suffix(&self) -> String {
        self.licence.as_ref().map_or_else(String::new, |gate| gate.title_suffix(ui_lang()))
    }

    /// The soft red bar under the ribbon is up.
    pub(crate) fn licence_bar_shown(&self) -> bool {
        self.licence.as_ref().is_some_and(Gate::is_read_only)
    }

    pub(crate) fn licence_bar(&mut self, ui: &mut egui::Ui) {
        let Some(gate) = self.licence.as_mut() else { return };
        // The shell may lay a slot out twice in one pass (to size it, then to draw it). The bar is made of
        // plain egui widgets, so each call of a pass gets its own id, or egui reports a clash.
        let (slot, pass) = (egui::Id::unique("licenceBar-calls"), ui.ctx().cumulative_pass_nr());
        let nth = ui.ctx().data_mut(|d| {
            let calls: &mut (u64, u32) = d.get_temp_mut_or_default(slot);
            *calls = if calls.0 == pass { (pass, calls.1 + 1) } else { (pass, 0) };
            calls.1
        });
        ui.push_id(("licenceBar", nth), |ui| gate.notice_bar(ui, ui_lang()));
    }

    /// The same lock with a gate made by the caller (tests force an ended licence this way).
    #[cfg(test)]
    pub(crate) fn with_gate(mut self, gate: Gate) -> Self {
        self.licence = Some(gate);
        self
    }

    /// Help › Licence: name, e-mail, plan, end date, Manage account and Sign out of all programs.
    pub(crate) fn open_licence_account(&mut self) {
        if let Some(gate) = self.licence.as_mut() {
            gate.open_account();
        }
    }
}
