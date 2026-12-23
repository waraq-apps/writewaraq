//! The AI assistants: three ribbon buttons and a docked side panel (`waraq-ai`). The panel is the provider's own
//! web chat, where the person signs in with their own plan; the document goes out on the clipboard when they ask,
//! and what comes back is what they copy from the chat. The advanced mode uses their own API key.
//! Nothing is sent before the person asks, and an insert or a replace shows a preview and can be undone.

use std::collections::BTreeMap;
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
    settings: &'a mut BTreeMap<String, String>,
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
    fn insert_after_selection(&mut self, text: &str) {
        // The caret goes to the end of the selection, then the text goes in as a new paragraph: one undo step.
        // A selection that takes its paragraph mark ends at the start of the next one, so the break goes after.
        let whole = self.app.session.selected_text().ends_with('\n');
        let _ = self.app.session.run("select.collapse", &json!({"end": true}));
        let text = if whole { format!("{text}\n") } else { format!("\n{text}") };
        let _ = self.app.session.run("edit.pasteText", &json!({"text": text}));
    }
    fn replace_selection(&mut self, text: &str) -> bool {
        let old = self.app.session.selected_text();
        if old.is_empty() {
            return false;
        }
        // Keep the paragraph mark the selection took, or the next line joins the new text.
        let mut text = text.to_string();
        if old.ends_with('\n') && !text.ends_with('\n') {
            text.push('\n');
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
    fn clipboard_is_private(&mut self) -> bool {
        #[cfg(windows)]
        return private_on_clipboard();
        #[cfg(not(windows))]
        false
    }
}

/// Whether the app that put the current text on the clipboard marked it private, as password managers do: the
/// "exclude from monitoring" format, or the history / cloud flags set to 0. Such text is never offered.
#[cfg(windows)]
fn private_on_clipboard() -> bool {
    use clipboard_win::{formats, get_clipboard, is_format_avail, register_format};
    let format = |name: &str| register_format(name).map(|f| f.get());
    if format("ExcludeClipboardContentFromMonitorProcessing").is_some_and(is_format_avail) {
        return true;
    }
    ["CanIncludeInClipboardHistory", "CanUploadToCloudClipboard"].iter().any(|name| {
        let Some(f) = format(name).filter(|f| is_format_avail(*f)) else { return false };
        let data: Result<Vec<u8>, _> = get_clipboard(formats::RawData(f));
        data.is_ok_and(|d| d.len() >= 4 && u32::from_le_bytes([d[0], d[1], d[2], d[3]]) == 0)
    })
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
    // The model chosen and the consent given, per assistant, are kept with the other preferences.
    let mut settings = std::mem::take(&mut app.ui.ai);
    let ctx = ui.ctx().clone();
    #[cfg(windows)]
    let handle = parent(app, &ctx);
    let lang = if ar { Lang::Ar } else { Lang::En };
    let mut closed = false;
    let place = if ar { egui::Panel::left("waraq_ai_panel") } else { egui::Panel::right("waraq_ai_panel") };
    place.default_size(380.0).min_size(300.0).resizable(true).frame(egui::Frame::NONE.fill(waraq_ai::Skin::of(provider, dark).bg)).show(ui, |ui| {
        let mut host = WriteHost { app: &mut *app, settings: &mut settings, allowed, ctx };
        #[cfg(windows)]
        let events = panel.ui_web(ui, &mut host, lang, dark, handle.as_ref());
        // Elsewhere the advanced mode (the person's own API key) is the panel.
        #[cfg(not(windows))]
        let events = panel.ui(ui, &mut host, lang, dark, false);
        closed = events.close;
    });
    app.ai.panel = Some(panel);
    app.ui.ai = settings;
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
    "Dismiss",
    "Gemini",
    "Insert after selection",
    "Insert from clipboard",
    "Open in browser",
    "Replace selection from clipboard",
    "Replace selection with reply",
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

/// A stand-in for the provider in the review pictures: it answers the model list and one chat with a fixed reply, and
/// never touches the network.
#[cfg(test)]
struct MockProvider {
    reply: String,
}

#[cfg(test)]
impl waraq_ai::Transport for MockProvider {
    fn send(
        &self,
        req: &waraq_ai::provider::HttpRequest,
        on_head: &mut dyn FnMut(waraq_ai::transport::Head),
        on_chunk: &mut dyn FnMut(&[u8]) -> bool,
    ) -> Result<(), waraq_ai::transport::NetError> {
        on_head(waraq_ai::transport::Head { status: 200, retry_after: None });
        let body = if req.url.contains("/models") {
            json!({"data": [{"id": "claude-sonnet-4-5", "display_name": "Claude Sonnet 4.5", "lifecycle": "active"}, {"id": "claude-opus-4-1", "display_name": "Claude Opus 4.1", "lifecycle": "active"}, {"id": "claude-haiku-4-5", "display_name": "Claude Haiku 4.5", "lifecycle": "active"}]}).to_string()
        } else {
            let delta = json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": self.reply}});
            format!("event: content_block_delta\ndata: {delta}\n\nevent: message_stop\ndata: {{\"type\":\"message_stop\"}}\n\n")
        };
        on_chunk(body.as_bytes());
        Ok(())
    }
}

/// Opens the panel on Claude in the advanced mode with a key, consent and a mocked provider that answers with `reply`.
#[cfg(test)]
pub(crate) fn show_mock_chat(app: &mut WordApp, reply: &str) {
    let provider = Provider::Claude;
    let store = Arc::new(waraq_ai::MemoryStore::new());
    store.save(provider, &waraq_ai::provider::Key::new("test-key").expect("a key")).expect("saved");
    let mut panel = Panel::new(provider, Arc::new(MockProvider { reply: reply.to_string() }), store);
    panel.set_api_mode(true);
    app.ai.panel = Some(panel);
    app.ai.shown = Some(provider);
    app.ui.ai.insert(format!("ai.consent.{}", provider.id()), "1".into());
    app.ui.ai.insert(format!("ai.model.{}", provider.id()), "claude-sonnet-4-5".into());
}

/// Raises the clipboard-watch bar as if the person had pressed the provider's own copy button on a reply.
#[cfg(all(test, windows))]
pub(crate) fn show_copied_reply(app: &mut WordApp, text: &str) {
    if let Some(panel) = app.ai.panel.as_mut() {
        panel.offer_copied(text);
    }
}
