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
    /// The window the panel belongs to: the one that opened it. Only that window draws it.
    owner: Option<u64>,
    /// What the theme answers were when last logged: the interface's, and this part of the window's own.
    themes: Option<(bool, bool)>,
}

/// Opens the panel on `provider` in this window, or closes it when this window already shows that assistant.
pub(crate) fn toggle(app: &mut WordApp, provider: Provider) {
    let window = app.windows.shown();
    if app.ai.shown == Some(provider) && app.ai.owner == Some(window) {
        app.ai.shown = None;
        return;
    }
    app.ai.shown = Some(provider);
    app.ai.owner = Some(window);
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
        // The caret goes to the end of the selected text, then the reply goes in as a new paragraph: one undo step.
        self.leave_paragraph_mark();
        let _ = self.app.session.run("select.collapse", &json!({"end": true}));
        let _ = self.app.session.run("edit.pasteText", &json!({"text": format!("\n{}", text.trim_end_matches('\n'))}));
    }
    fn replace_selection(&mut self, text: &str) -> bool {
        if self.app.session.selected_text().is_empty() {
            return false;
        }
        self.leave_paragraph_mark();
        self.app.session.run("edit.pasteText", &json!({"text": text.trim_end_matches('\n')})).is_ok()
    }
    fn document_state(&mut self) -> (u64, u64) {
        (self.app.session.document_id(), self.app.session.rev())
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

impl WriteHost<'_> {
    /// Selecting a paragraph takes its mark, so the selection ends at the start of the next one. Pasting over that
    /// would join the next paragraph to the new text and lose its style, so the end moves back before the mark.
    fn leave_paragraph_mark(&mut self) {
        let s = &mut self.app.session;
        let (start, end) = s.sel.ordered();
        if end.off != 0 || end.path == start.path {
            return;
        }
        let mut before = end.path.clone();
        let Some(last) = before.0.last_mut().filter(|i| **i > 0) else { return };
        *last -= 1;
        let Some(len) = s.doc.para(end.story, &before).map(|p| p.text.len()) else { return };
        s.sel = writewaraq_engine::Selection { anchor: start, focus: writewaraq_doc::Pos::new(end.story, before, len) };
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
fn parent(ctx: &egui::Context) -> Option<waraq_ai::Parent> {
    // The window being drawn now, which need not be the active one.
    let viewport = ctx.viewport_id();
    waraq::ui::runtime::windows::WindowHost::of(ctx).raw_window_handle(viewport).map(waraq_ai::Parent::new)
}

/// The docked panel: at the start of the reading direction's far side, left in Arabic as in the design.
pub(crate) fn side(app: &mut WordApp, ui: &mut Ui) {
    let Some(provider) = app.ai.shown else { return };
    let ar = crate::i18n::current().code() == "ar";
    let window = app.windows.shown();
    if *app.ai.owner.get_or_insert(window) != window {
        return;
    }
    // The program's own answer: a part of a window can carry egui's light style in a dark interface.
    let dark = app.ui_is_dark();
    let themes = (dark, ui.visuals().dark_mode);
    if app.ai.themes != Some(themes) {
        app.ai.themes = Some(themes);
        log::info!("ai panel: interface dark={}, this ui dark={}, context dark={}", themes.0, themes.1, ui.ctx().global_style().visuals.dark_mode);
    }
    let allowed = app.licence.as_ref().is_none_or(|g| g.allows("ai"));
    let mut panel = app.ai.panel.take().unwrap_or_else(|| Panel::new(provider, Arc::new(waraq_ai::UreqTransport::new()), store()));
    // The header mark comes from the family's icon set, as the ribbon's does.
    panel.set_mark(crate::icons::shared::paint_mark);
    // The model chosen and the consent given, per assistant, are kept with the other preferences.
    let mut settings = std::mem::take(&mut app.ui.ai);
    let ctx = ui.ctx().clone();
    let lang = if ar { Lang::Ar } else { Lang::En };
    let mut closed = false;
    let place = if ar { egui::Panel::left("waraq_ai_panel") } else { egui::Panel::right("waraq_ai_panel") };
    place.default_size(380.0).min_size(300.0).resizable(true).frame(egui::Frame::NONE.fill(waraq_ai::Skin::of(provider, dark).bg)).show(ui, |ui| {
        let mut host = WriteHost { app: &mut *app, settings: &mut settings, allowed, ctx };
        #[cfg(windows)]
        let events = panel.ui_web(ui, &mut host, lang, dark);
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

/// Puts the provider's page where the panel left room, or hides it. Every frame of every window ends here: the
/// page is a window of its own above everything this program paints, so it is hidden whenever the panel was not
/// drawn (closed, the File page, no document, the licence screen) or a dialog or list is over it.
#[cfg(windows)]
pub(crate) fn place(app: &mut WordApp, ctx: &egui::Context, window: u64) {
    if app.ai.owner != Some(window) {
        return;
    }
    // A command that brought another window in ended the drawing: hide until this window draws whole.
    let moved = app.windows.shown() != window;
    let dialog = !app.dialog_host.is_empty();
    let lang = if crate::i18n::current().code() == "ar" { Lang::Ar } else { Lang::En };
    let handle = app.ai.shown.and_then(|_| parent(ctx));
    let Some(panel) = app.ai.panel.as_mut() else { return };
    panel.place_page(ctx, handle.as_ref(), lang, |room| moved || dialog || layer_over(ctx, room));
    if let Some(why) = panel.take_page_problem() {
        log::warn!("ai panel: the page could not be made: {why}");
    }
}

/// Whether a menu, list or floating window of the program reaches over `room`. Hover tips don't count.
#[cfg(windows)]
fn layer_over(ctx: &egui::Context, room: egui::Rect) -> bool {
    let over = ctx.memory(|m| {
        m.areas().visible_layer_ids().into_iter().find(|layer| {
            matches!(layer.order, egui::Order::Middle | egui::Order::Foreground) && m.area_rect(layer.id).is_some_and(|r| r.intersects(room.shrink(1.0)))
        })
    });
    if let Some(layer) = over {
        log::debug!("ai panel: page hidden under {layer:?}");
    }
    over.is_some()
}

impl WordApp {
    /// For the very end of the app, before the process is ended: closes the panel's pages and waits up to three
    /// seconds for their browser processes, so the sign-in is on disk. `false` when the three seconds ran out.
    pub fn close_assistant_pages(&mut self) -> bool {
        #[cfg(windows)]
        if let Some(panel) = self.ai.panel.as_mut()
            && !panel.close_pages(std::time::Duration::from_secs(3))
        {
            log::warn!("ai panel: its browser was still running after 3 s");
            return false;
        }
        true
    }
}

/// The panel closes with the window it belongs to; its page goes with that window.
pub(crate) fn follow_windows(app: &mut WordApp) {
    if app.ai.owner.is_some_and(|w| !app.windows.has(w)) {
        app.ai.owner = None;
        app.ai.shown = None;
        #[cfg(windows)]
        if let Some(panel) = app.ai.panel.as_mut() {
            panel.drop_pages();
        }
    }
}

/// English wording the assistants panel draws itself (it carries its own Arabic), plus the product
/// names. The interface-text audit treats these as known names, not as untranslated wording.
#[cfg(test)]
pub(crate) const PANEL_TEXTS: &[&str] = &[
    "ChatGPT",
    "Claude",
    "Click the chat box, press Ctrl+V, then Enter",
    "Copy selection for the chat",
    "Dismiss",
    "Gemini",
    "Insert after selection",
    "Insert from clipboard",
    "Model",
    "Open in browser",
    "Replace selection from clipboard",
    "Replace selection with reply",
    "Select some text in the document first.",
    "The site could not be reached. Check your internet connection.",
    "Try again",
    "Share the whole document",
    "Text that will go into the document",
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
            json!({"data": [{"id": "claude-sonnet-5-6", "display_name": "Claude Sonnet 5.6", "lifecycle": "active"}, {"id": "claude-opus-5-6", "display_name": "Claude Opus 5.6", "lifecycle": "active"}, {"id": "claude-haiku-5-5", "display_name": "Claude Haiku 5.5", "lifecycle": "active"}]}).to_string()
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
    app.ui.ai.insert(format!("ai.model.{}", provider.id()), "claude-sonnet-5-6".into());
}

/// The narrowest window whose Home tab has room for the assistants' group besides the «AI» menu at the end of the
/// tab row: below it the group would take the width of the Styles names.
pub(crate) const HOME_GROUP_MIN_WIDTH: f32 = 1600.0;

pub(crate) fn group_fits_home(app: &WordApp) -> bool {
    app.ctx.as_ref().is_some_and(|ctx| ctx.content_rect().width() >= HOME_GROUP_MIN_WIDTH)
}

/// «ui.assistant»: opens or closes the panel of the provider named.
pub(crate) fn command(app: &mut WordApp, name: Option<&str>) {
    if let Some(provider) = providers().into_iter().find(|p| Some(p.name()) == name) {
        toggle(app, provider);
    }
}

/// Raises the clipboard-watch bar as if the person had pressed the provider's own copy button on a reply.
#[cfg(all(test, windows))]
pub(crate) fn show_copied_reply(app: &mut WordApp, text: &str) {
    if let Some(panel) = app.ai.panel.as_mut() {
        panel.offer_copied(text);
    }
}

#[cfg(test)]
mod edit_tests {
    use super::*;
    use writewaraq_doc::{Document, Path, Pos, StoryRef};
    use writewaraq_engine::{Selection, Session};

    const EN: [&str; 4] = ["The title line", "First paragraph of the text", "Second paragraph of the text", "The last paragraph"];
    const AR: [&str; 4] = ["سطر العنوان", "الفقرة الأولى من النص", "الفقرة الثانية من النص", "الفقرة الأخيرة"];
    const STYLES: [&str; 4] = ["Heading1", "Quote", "Heading2", "Normal"];

    fn app(texts: [&str; 4]) -> WordApp {
        let mut session = Session::new(Document::from_text(&texts.join("\n")));
        for (i, style) in STYLES.iter().enumerate() {
            session.doc.para_mut(StoryRef::Body, &Path::top(i as _)).expect("a paragraph").props.style = Some(style.to_string());
        }
        WordApp::new(session, Default::default())
    }

    fn paragraphs(app: &WordApp) -> Vec<(String, Option<String>)> {
        app.session.doc.body.iter().filter_map(|b| b.as_para()).map(|p| (p.text.clone(), p.props.style.clone())).collect()
    }

    fn expect(texts: &[&str], styles: &[&str]) -> Vec<(String, Option<String>)> {
        texts.iter().zip(styles).map(|(t, s)| (t.to_string(), Some(s.to_string()))).collect()
    }

    fn select_paragraph(app: &mut WordApp, i: usize) {
        app.session.sel = Selection::caret(Pos::body(i, 0));
        app.session.run("select.paragraph", &json!({})).expect("selected");
    }

    fn edit<R>(app: &mut WordApp, f: impl FnOnce(&mut WriteHost<'_>) -> R) -> R {
        let mut settings = BTreeMap::new();
        f(&mut WriteHost { app, settings: &mut settings, allowed: true, ctx: egui::Context::default() })
    }

    #[test]
    fn replacing_a_whole_paragraph_keeps_its_mark_and_the_next_paragraphs_style() {
        for t in [EN, AR] {
            let mut a = app(t);
            select_paragraph(&mut a, 1);
            assert!(edit(&mut a, |h| h.replace_selection("NEW")));
            assert_eq!(paragraphs(&a), expect(&[t[0], "NEW", t[2], t[3]], &STYLES));
        }
    }

    #[test]
    fn replacing_two_paragraphs_leaves_the_one_after_them_alone() {
        for t in [EN, AR] {
            let mut a = app(t);
            a.session.sel = Selection { anchor: Pos::body(1, 0), focus: Pos::body(3, 0) };
            assert!(edit(&mut a, |h| h.replace_selection("NEW")));
            let got = paragraphs(&a);
            assert_eq!(got.iter().map(|p| p.0.as_str()).collect::<Vec<_>>(), [t[0], "NEW", t[3]]);
            assert_eq!(got[0].1.as_deref(), Some(STYLES[0]));
            assert!([Some(STYLES[1]), Some(STYLES[2])].contains(&got[1].1.as_deref()), "{:?}", got[1].1);
            assert_eq!(got[2].1.as_deref(), Some(STYLES[3]));
        }
    }

    #[test]
    fn replacing_the_last_paragraph_of_the_document() {
        for t in [EN, AR] {
            let mut a = app(t);
            select_paragraph(&mut a, 3);
            assert!(edit(&mut a, |h| h.replace_selection("NEW\n")));
            assert_eq!(paragraphs(&a), expect(&[t[0], t[1], t[2], "NEW"], &STYLES));
        }
    }

    #[test]
    fn inserting_after_a_paragraph_makes_a_new_one_and_keeps_the_next() {
        for t in [EN, AR] {
            let mut a = app(t);
            select_paragraph(&mut a, 1);
            edit(&mut a, |h| h.insert_after_selection("NEW"));
            let got = paragraphs(&a);
            assert_eq!(got.iter().map(|p| p.0.as_str()).collect::<Vec<_>>(), [t[0], t[1], "NEW", t[2], t[3]]);
            assert_eq!(got[1].1.as_deref(), Some(STYLES[1]));
            assert_eq!(got[3].1.as_deref(), Some(STYLES[2]));
        }
    }

    #[test]
    fn one_undo_restores_the_text_before_the_replace_and_keeps_earlier_edits() {
        for t in [EN, AR] {
            let mut a = app(t);
            let original = format!("{:?}", a.session.doc.body);
            a.session.sel = Selection::caret(Pos::body(0, 0));
            a.session.run("edit.pasteText", &json!({"text": "MINE "})).expect("typed");
            let mine = format!("{:?}", a.session.doc.body);
            select_paragraph(&mut a, 1);
            assert!(edit(&mut a, |h| h.replace_selection("NEW")));
            assert_ne!(format!("{:?}", a.session.doc.body), mine);
            edit(&mut a, |h| h.undo());
            assert_eq!(format!("{:?}", a.session.doc.body), mine, "one undo gives back the text before the replace");
            edit(&mut a, |h| h.undo());
            assert_eq!(format!("{:?}", a.session.doc.body), original, "the person's own edit was its own step");
        }
    }

    /// In the panel itself: no «Undo» after a copy, one after an edit.
    #[cfg(windows)]
    #[test]
    fn the_panel_offers_undo_only_after_it_changed_the_document() {
        use egui_kittest::kittest::Queryable;
        let lang = crate::i18n::Lang::from_code("en").expect("English");
        crate::i18n::apply_language(lang);
        let mut a = app(EN);
        a.ui.language = "en".into();
        a.stub_update_check();
        select_paragraph(&mut a, 1);
        toggle(&mut a, Provider::Claude);
        let mut h: egui_kittest::Harness<'static, WordApp> = crate::test_harness::builder_with_fonts(move || crate::ui_fonts(lang))
            .with_size(egui::vec2(1440.0, 900.0))
            .allow_missing_glyphs()
            .with_accessibility_check(false)
            .build_eframe(|_| a);
        let steps = |h: &mut egui_kittest::Harness<'static, WordApp>| {
            for _ in 0..10 {
                h.step();
            }
        };
        // The title bar has its own Undo; only the panel's, below the ribbon, is counted.
        let panel_undo = |h: &egui_kittest::Harness<'static, WordApp>| h.query_all_by_label("Undo").filter(|n| n.rect().min.y > 160.0).count();
        steps(&mut h);
        h.get_by_label("Copy selection for the chat").click();
        steps(&mut h);
        assert_eq!(panel_undo(&h), 0, "nothing changed yet, so there is nothing to undo");
        show_copied_reply(h.state_mut(), "A tighter version of that paragraph.");
        steps(&mut h);
        h.get_by_label("Replace selection with reply").click();
        steps(&mut h);
        assert_eq!(panel_undo(&h), 1);
        // Once the person changes the document, «Undo» would take that back instead: the panel stops offering it.
        h.state_mut().session.run("text.insert", &json!({"text": "word"})).expect("typed");
        steps(&mut h);
        assert_eq!(panel_undo(&h), 0, "the document changed after the insert");
    }

    /// An answer goes in, the person types a word and undoes once: the word goes, the answer stays.
    #[test]
    fn one_undo_after_typing_keeps_the_inserted_answer() {
        for t in [EN, AR] {
            let mut a = app(t);
            select_paragraph(&mut a, 1);
            edit(&mut a, |h| h.insert_after_selection("ANSWER"));
            let with_answer = paragraphs(&a);
            a.session.run("text.insert", &json!({"text": " word"})).expect("typed");
            assert_ne!(paragraphs(&a), with_answer, "the word went in");
            a.session.run("edit.undo", &json!({})).expect("undone");
            assert_eq!(paragraphs(&a), with_answer);
        }
    }

    /// The real Windows clipboard, on the CI machine only (it overwrites the clipboard, so it does nothing elsewhere).
    #[cfg(windows)]
    #[test]
    fn what_a_password_manager_marks_private_is_never_offered() {
        if std::env::var("GITHUB_ACTIONS").as_deref() != Ok("true") {
            return;
        }
        fn put(text: &str, mark: Option<(&str, [u8; 4])>) {
            let _open = clipboard_win::Clipboard::new_attempts(20).expect("the clipboard");
            clipboard_win::raw::empty().expect("emptied");
            clipboard_win::raw::set_string_with(text, clipboard_win::options::NoClear).expect("text");
            if let Some((name, value)) = mark {
                let format = clipboard_win::register_format(name).expect("a format").get();
                clipboard_win::raw::set_without_clear(format, &value).expect("mark");
            }
        }
        let mut a = app(EN);
        let mut panel = Panel::new(Provider::Claude, Arc::new(waraq_ai::UreqTransport::new()), Arc::new(waraq_ai::MemoryStore::new()));
        edit(&mut a, |h| {
            put("dummy text that was there before", None);
            panel.watch_clipboard_at(10.0, h);
            let marks = [
                ("ExcludeClipboardContentFromMonitorProcessing", [1, 0, 0, 0]),
                ("CanIncludeInClipboardHistory", [0, 0, 0, 0]),
                ("CanUploadToCloudClipboard", [0, 0, 0, 0]),
            ];
            let mut now = 10.0;
            for mark in marks {
                now += 0.6;
                put(&format!("dummy private text for {}", mark.0), Some(mark));
                assert!(h.clipboard_is_private(), "{}", mark.0);
                panel.watch_clipboard_at(now, h);
                assert_eq!(panel.offered(), None, "{}", mark.0);
            }
            now += 0.6;
            put("an ordinary dummy reply to offer", None);
            assert!(!h.clipboard_is_private());
            panel.watch_clipboard_at(now, h);
            assert_eq!(panel.offered(), Some("an ordinary dummy reply to offer"));
        });
    }

    /// API mode with a long reply: the preview scrolls in its own box, so the privacy line and the message box stay
    /// inside the window; with nothing selected, «Replace selection» cannot be pressed.
    #[test]
    fn a_long_preview_keeps_the_privacy_line_and_the_message_box_on_screen() {
        use egui::accesskit::Role;
        use egui_kittest::kittest::{NodeT, Queryable};
        let lang = crate::i18n::Lang::from_code("en").expect("English");
        crate::i18n::apply_language(lang);
        let mut a = app(EN);
        a.ui.language = "en".into();
        a.stub_update_check();
        show_mock_chat(&mut a, &"A long reply paragraph that goes on and on.\n\n".repeat(40));
        let mut h: egui_kittest::Harness<'static, WordApp> = crate::test_harness::builder_with_fonts(move || crate::ui_fonts(lang))
            .with_size(egui::vec2(1440.0, 900.0))
            .allow_missing_glyphs()
            .with_accessibility_check(false)
            .build_eframe(|_| a);
        let steps = |h: &mut egui_kittest::Harness<'static, WordApp>, n: usize| {
            for _ in 0..n {
                h.step();
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        };
        steps(&mut h, 30);
        h.get_by_role(Role::MultilineTextInput).click();
        steps(&mut h, 3);
        h.get_by_role(Role::MultilineTextInput).type_text("Rewrite it");
        steps(&mut h, 3);
        h.key_press(egui::Key::Enter);
        steps(&mut h, 30);
        assert!(h.get_by_label("Replace selection").accesskit_node().is_disabled(), "nothing is selected");
        h.get_by_label("Insert into document").click();
        steps(&mut h, 15);
        for part in ["Apply", "Share the whole document", "Model"] {
            let found: Vec<_> = h.query_all_by_label(part).map(|n| n.rect()).collect();
            assert!(!found.is_empty() && found.iter().all(|r| r.max.y <= 900.0), "{part} is off the window: {found:?}");
        }
        let privacy = h.get_by_label_contains("your message only").rect();
        assert!(privacy.max.y <= 900.0, "the privacy line is off the window: {privacy:?}");
        let boxes: Vec<_> = h.query_all_by_role(Role::MultilineTextInput).map(|n| n.rect()).collect();
        assert!(boxes.iter().any(|r| r.min.y > privacy.min.y && r.max.y <= 900.0), "the message box is off the window: {boxes:?}");
    }

    /// «AI» stands at the end of the tab row at every width, clear of Comments, Editing and Share, and its menu
    /// opens a panel. The assistants' group joins it on Home only where the window has room for it.
    #[test]
    fn the_ai_menu_is_on_the_tab_row_at_every_width() {
        use egui_kittest::kittest::{NodeT, Queryable};
        let lang = crate::i18n::Lang::from_code("en").expect("English");
        for width in [683.0_f32, 1100.0, 1280.0, 1920.0] {
            crate::i18n::apply_language(lang);
            let mut a = app(EN);
            a.ui.language = "en".into();
            a.stub_update_check();
            let mut h: egui_kittest::Harness<'static, WordApp> = crate::test_harness::builder_with_fonts(move || crate::ui_fonts(lang))
                .with_size(egui::vec2(width, 800.0))
                .allow_missing_glyphs()
                .with_accessibility_check(false)
                .build_eframe(|_| a);
            for _ in 0..8 {
                h.step();
            }
            let tab_row = h.get_by_role_and_label(egui::accesskit::Role::Tab, "Home").rect();
            let on_tab_row = |h: &egui_kittest::Harness<'static, WordApp>, label: &str| {
                let found: Vec<egui::Rect> = h
                    .query_all_by_role(egui::accesskit::Role::Button)
                    .filter(|n| n.accesskit_node().label().as_deref() == Some(label))
                    .map(|n| n.rect())
                    .filter(|r| r.center().y > tab_row.min.y && r.center().y < tab_row.max.y)
                    .collect();
                assert_eq!(found.len(), 1, "{width}: «{label}» on the tab row: {found:?}");
                found[0]
            };
            let ends: Vec<(&str, egui::Rect)> = ["AI", "Comments", "Editing", "Share"].iter().map(|l| (*l, on_tab_row(&h, l))).collect();
            for (i, (name, r)) in ends.iter().enumerate() {
                assert!(r.min.x >= 0.0 && r.max.x <= width + 0.5, "{width}: {name} is off the window: {r:?}");
                for (other, s) in &ends[i + 1..] {
                    assert!(!r.shrink(0.5).intersects(*s), "{width}: {name} {r:?} overlaps {other} {s:?}");
                }
            }
            let group = h.query_all_by_label("ChatGPT").next().is_some();
            assert_eq!(group, width >= super::HOME_GROUP_MIN_WIDTH, "{width}: the group on Home");
            let at = ends[0].1.center();
            h.get_all_by_role(egui::accesskit::Role::Button)
                .find(|n| n.rect().center() == at)
                .expect("the AI button")
                .click();
            for _ in 0..6 {
                h.step();
            }
            h.get_by_role_and_label(egui::accesskit::Role::MenuItem, "Claude").click();
            for _ in 0..6 {
                h.step();
            }
            assert!(h.state().ai.shown.is_some(), "{width}: the menu opened the panel");
        }
    }
}
