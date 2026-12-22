//! The AI assistants: three ribbon buttons and a docked side panel (`waraq-ai`). The panel is the provider's own
//! web chat, where the person signs in with their own plan; the document goes out on the clipboard when they ask,
//! and what comes back is what they copy from the chat. The advanced mode uses their own API key.
//! Nothing is sent before the person asks, and an insert or a replace shows a preview and can be undone.

use std::collections::HashMap;
use std::sync::Arc;

use egui::Ui;
use serde_json::json;
use waraq_ai::{Context as AiContext, Host, KeyStore, Lang, Panel, Provider};

use crate::WordApp;

/// The three assistants, in the order of the ribbon group.
pub(crate) fn providers() -> [Provider; 3] {
    Provider::ALL
}

#[derive(Default)]
pub(crate) struct AiState {
    /// The assistant shown, or none while the panel is closed.
    shown: Option<Provider>,
    panel: Option<Panel>,
    settings: HashMap<String, String>,
}

/// Opens the panel on `provider`, or closes it when that assistant is already the one shown.
pub(crate) fn toggle(app: &mut WordApp, provider: Provider) {
    if app.ai.shown == Some(provider) {
        app.ai.shown = None;
        return;
    }
    app.ai.shown = Some(provider);
    if let Some(panel) = app.ai.panel.as_mut() {
        panel.open(provider);
    }
}

fn store() -> Arc<dyn KeyStore> {
    #[cfg(windows)]
    return Arc::new(waraq_ai::CredentialStore::new("WriteWaraq"));
    #[cfg(not(windows))]
    return Arc::new(waraq_ai::MemoryStore::new());
}

/// What the panel reads and does in this window. The panel itself is taken out of the app while it draws.
struct WriteHost<'a> {
    app: &'a mut WordApp,
    settings: &'a mut HashMap<String, String>,
    allowed: bool,
    ctx: egui::Context,
}

impl Host for WriteHost<'_> {
    fn app_name(&self) -> String {
        "WriteWaraq".to_string()
    }
    fn context(&self) -> AiContext {
        AiContext { document: self.app.session.counted_text(), selection: self.app.session.selected_text() }
    }
    fn insert(&mut self, text: &str) {
        // One command, one undo step, as Keep Text Only does (new lines become paragraphs).
        let _ = self.app.session.run("edit.pasteText", &json!({"text": text}));
    }
    fn replace_selection(&mut self, text: &str) -> bool {
        if self.app.session.selected_text().is_empty() {
            return false;
        }
        self.app.session.run("edit.pasteText", &json!({"text": text})).is_ok()
    }
    fn undo(&mut self) {
        let _ = self.app.session.run("edit.undo", &json!({}));
    }
    fn allowed(&self) -> bool {
        self.allowed
    }
    fn setting(&self, key: &str) -> Option<String> {
        self.settings.get(key).cloned()
    }
    fn set_setting(&mut self, key: &str, value: &str) {
        self.settings.insert(key.to_string(), value.to_string());
    }
    fn copy(&mut self, text: &str) {
        self.ctx.copy_text(text.to_string());
    }
    fn clipboard(&mut self) -> Option<String> {
        arboard::Clipboard::new().ok()?.get_text().ok()
    }
}

/// The window the page sits in: this window's own handle, from the framework. It is `None` until the OS window is
/// found (the next frame has it), and the panel says so and offers «فتح في المتصفح».
#[cfg(windows)]
fn parent(app: &WordApp, ctx: &egui::Context) -> Option<waraq_ai::Parent> {
    let viewport = app.active_viewport();
    waraq::ui::runtime::windows::WindowHost::of(ctx).raw_window_handle(viewport).map(waraq_ai::Parent::new)
}

/// The docked panel: at the start of the reading direction's far side, left in Arabic as in the design.
pub(crate) fn side(app: &mut WordApp, ui: &mut Ui) {
    let Some(provider) = app.ai.shown else { return };
    let ar = crate::i18n::current().code() == "ar";
    let dark = ui.visuals().dark_mode;
    let allowed = app.licence.as_ref().is_none_or(|g| g.allows("ai"));
    let mut panel = app.ai.panel.take().unwrap_or_else(|| Panel::new(provider, Arc::new(waraq_ai::UreqTransport::new()), store()));
    let mut settings = std::mem::take(&mut app.ai.settings);
    let ctx = ui.ctx().clone();
    #[cfg(windows)]
    let handle = parent(app, &ctx);
    let lang = if ar { Lang::Ar } else { Lang::En };
    let mut closed = false;
    let place = if ar { egui::Panel::left("waraq_ai_panel") } else { egui::Panel::right("waraq_ai_panel") };
    place.default_size(380.0).min_size(300.0).resizable(true).frame(egui::Frame::NONE).show(ui, |ui| {
        let mut host = WriteHost { app: &mut *app, settings: &mut settings, allowed, ctx };
        #[cfg(windows)]
        let events = panel.ui_web(ui, &mut host, lang, dark, handle.as_ref());
        // Elsewhere the advanced mode (the person's own API key) is the panel.
        #[cfg(not(windows))]
        let events = panel.ui(ui, &mut host, lang, dark, false);
        closed = events.close;
    });
    app.ai.panel = Some(panel);
    app.ai.settings = settings;
    if closed {
        app.ai.shown = None;
    }
}

/// English wording the assistants panel draws itself (it carries its own Arabic), plus the product
/// names. The interface-text audit treats these as known names, not as untranslated wording.
#[cfg(test)]
pub(crate) const PANEL_TEXTS: &[&str] = &[
    "ChatGPT",
    "Claude",
    "Gemini",
    "Insert from clipboard",
    "Open in browser",
    "Replace selection from clipboard",
    "Send selection to chat",
    "The app window is not available.",
    "The page can't be shown here. Use \u{201c}Open in browser\u{201d}.",
];

/// Opens the panel on `provider` in the advanced mode (the person's own API key), for the review pictures.
#[cfg(test)]
pub(crate) fn show_api_mode(app: &mut WordApp, provider: Provider) {
    let mut panel = Panel::new(provider, Arc::new(waraq_ai::UreqTransport::new()), Arc::new(waraq_ai::MemoryStore::new()));
    panel.set_api_mode(true);
    app.ai.panel = Some(panel);
    app.ai.shown = Some(provider);
}
