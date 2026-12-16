//! The Waraq licence lock (`waraq-licence`): the same lock as PDFWaraq. The owner plan never locks; a trial, 6-month or
//! 1-year plan that has ended leaves the program read-only. The gate is started by the desktop app only
//! ([`WordApp::with_licence`]); a window without one (tests, the web) is not locked.

use waraq_licence::Config;
use waraq_licence::ui::{Access, AppName, Gate, Lang};

use crate::WordApp;

/// Commands a read-only program still runs although they save or leave the file different.
fn saves(id: &str) -> bool {
    id.starts_with("file.save") || id.starts_with("file.export") || id.starts_with("file.rename")
}

/// Whether read-only mode refuses command `id`: every save and export, and every command that changes the document.
pub(crate) fn refuses(app: &WordApp, id: &str) -> bool {
    if app.licence_can_edit() {
        return false;
    }
    saves(id) || app.session.registry.get(id).is_some_and(|spec| spec.mutates)
}

impl WordApp {
    /// Locks this window the way PDFWaraq is locked: sign-in by e-mail code, the plan Aaref set on waraqapps.com.
    #[must_use]
    pub fn with_licence(mut self) -> Self {
        self.licence = Some(Gate::start(Config::new("write", env!("CARGO_PKG_VERSION")), AppName::new("WriteWaraq", "مستندات ورق")));
        self
    }

    /// Starts the once-a-day check for a newer version (background, silent offline). When there is one, a thin bar
    /// says so: «حدّث الآن» opens the Waraq Hub, which installs it; «لاحقاً» hides it until the next version.
    #[must_use]
    pub fn with_update_notice(mut self, ctx: &egui::Context) -> Self {
        self.update_bar = Some(waraq_update_notice::ui::UpdateBar::for_program("write", env!("CARGO_PKG_VERSION"), ctx));
        self
    }

    /// The update bar in its slot under the ribbon, when a newer version is known.
    pub(crate) fn update_bar_ui(&mut self, ui: &mut egui::Ui) {
        let lang = if crate::i18n::current().code() == "ar" { Lang::Ar } else { Lang::En };
        if let Some(bar) = self.update_bar.as_mut() {
            let _ = bar.show_inline(ui, lang);
        }
    }

    /// True when the licence screen drew this frame in place of the program.
    pub(crate) fn licence_blocks_frame(&mut self, ui: &mut egui::Ui) -> bool {
        let lang = if crate::i18n::current().code() == "ar" { Lang::Ar } else { Lang::En };
        self.licence.as_mut().is_some_and(|gate| gate.show(ui, lang) == Access::Blocked)
    }

    /// Whether the licence lets the person edit and save; true without a gate.
    pub(crate) fn licence_can_edit(&self) -> bool {
        self.licence.as_ref().is_none_or(Gate::can_edit)
    }

    /// Help › Licence: name, e-mail, plan, end date, Manage account and Sign out of all programs.
    pub(crate) fn open_licence_account(&mut self) {
        if let Some(gate) = self.licence.as_mut() {
            gate.open_account();
        }
    }
}
