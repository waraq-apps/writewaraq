//! Agents in the open window (`agents.rs`): the agent link follows the launcher's switch, and what
//! agents do reads and writes only inside their folders. The link, the switch and the Agents page
//! have their own tests in waraq-automation.

use std::path::{Path, PathBuf};
use std::time::Duration;

use egui_kittest::kittest::Queryable;
use waraq::automation::agents::{AgentLink, AgentSwitch, CONNECTION_FILE, find_window};
use waraq::automation::client::ControlClient;
use waraq::automation::control::{ControlRequest, Reply};
use serde_json::json;

use super::Agents;
use crate::{Services, WordApp, control};

/// A fresh folder, removed when dropped.
struct Folder(PathBuf);

impl Folder {
    fn new(tag: &str) -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("writewaraq-agents-{tag}-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn settings(&self) -> PathBuf {
        self.0.join("settings")
    }

    fn agent_folder(&self) -> PathBuf {
        self.0.join("Agents").join("WriteWaraq")
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// An app whose agent link keeps its files in `dir`'s settings folder and whose default agent
/// folder is in `dir`, with `switch` as the launcher's switch.
fn linked(dir: &Folder, switch: AgentSwitch) -> WordApp {
    let link = AgentLink::new(Some(dir.settings()), "WriteWaraq test");
    let agents = Agents::new(link, switch).with_default_folder(Some(dir.agent_folder()));
    let mut app = WordApp::new(writewaraq_engine::Session::new(writewaraq_doc::Document::new()), Services::default()).with_agents(agents);
    app.fonts_frames = 2;
    app
}

fn port(app: &WordApp) -> Option<u16> {
    app.agents.as_ref().and_then(|agents| agents.status().port)
}

fn set_switch(app: &mut WordApp, switch: AgentSwitch) {
    if let Some(agents) = app.agents.as_mut() {
        agents.switch = switch;
    }
}

/// With the AI-MCP flag the launcher's switch alone starts the agent link and publishes where it
/// listens; turning it off there stops it and removes the file, with no restart.
#[test]
fn the_launcher_switch_starts_and_stops_the_agent_link() {
    let dir = Folder::new("switch");
    let ctx = crate::test_harness::context();
    let mut app = linked(&dir, AgentSwitch::fixed(true, false));
    app.sync_agents(&ctx);
    assert!(port(&app).is_none() && app.control.is_none(), "off in the launcher: nothing listens");
    assert!(!dir.settings().join(CONNECTION_FILE).exists());

    set_switch(&mut app, AgentSwitch::fixed(true, true));
    app.sync_agents(&ctx);
    let on = port(&app);
    assert!(on.is_some() && app.control.is_some(), "on in the launcher: the link serves; link: {}", app.agent_link_json());
    assert!(dir.settings().join(CONNECTION_FILE).is_file(), "and says where");
    let roots = app.agent_roots().expect("agent requests are confined");
    assert!(roots.write_root().is_some_and(|root| root.ends_with("WriteWaraq")), "to the agent folder");
    app.sync_agents(&ctx);
    assert_eq!(port(&app), on, "no change, no restart");
    assert_eq!(app.agent_link_json()["port"], json!(on));

    set_switch(&mut app, AgentSwitch::fixed(true, false));
    app.sync_agents(&ctx);
    assert!(port(&app).is_none() && app.control.is_none() && app.agent_roots().is_none(), "off again: it stops");
    assert!(!dir.settings().join(CONNECTION_FILE).exists(), "and the file goes");
}

/// Without the AI-MCP flag the launcher's list means nothing, and WriteWaraq had no consent of its
/// own before the switch: agents stay out.
#[test]
fn without_the_flag_agents_stay_out() {
    let dir = Folder::new("flag");
    let ctx = crate::test_harness::context();
    let mut app = linked(&dir, AgentSwitch::fixed(false, true));
    app.sync_agents(&ctx);
    assert!(port(&app).is_none() && app.control.is_none());
}

/// End to end over the agent link's port, token file and challenge handshake: an agent's save goes
/// into the agent folder and is refused outside it.
#[test]
fn an_agent_saves_inside_its_folder_and_is_refused_outside() {
    let dir = Folder::new("save");
    let ctx = crate::test_harness::context();
    let mut app = linked(&dir, AgentSwitch::fixed(true, true));
    app.sync_agents(&ctx);
    let window = find_window(&dir.settings(), "WriteWaraq")
        .unwrap()
        .unwrap_or_else(|| panic!("the window accepts agents; link: {}", app.agent_link_json()));
    let addr = window.addr().parse().unwrap();
    let token = window.token.clone();
    let inside = dir.agent_folder().join("inside.docx");
    let outside = dir.0.join("outside.docx");
    let (to_inside, to_outside) = (inside.clone(), outside.clone());
    let agent = std::thread::spawn(move || {
        let mut client = ControlClient::connect_challenged(addr, &token).unwrap();
        let save = |client: &mut ControlClient, path: &Path| client.call("engine.execute", json!({"command": "file.save", "params": {"path": path}}));
        (save(&mut client, &to_inside), save(&mut client, &to_outside))
    });
    while !agent.is_finished() {
        app.control_logic(&ctx);
        std::thread::sleep(Duration::from_millis(5));
    }
    let (saved, refused) = agent.join().unwrap();
    assert!(saved.is_ok(), "{saved:?}");
    assert!(inside.is_file());
    assert!(refused.is_err_and(|e| e.contains("outside")), "refused outside the agent folder");
    assert!(!outside.exists());
}

/// A key an agent sends acts for the agent: its Ctrl+S doesn't save a document outside the agent
/// folder. The person's own save of the same document does.
#[test]
fn an_agents_shortcut_saves_only_inside_its_folder() {
    let dir = Folder::new("keys");
    let outside = dir.0.join("person.docx");
    let mut app = linked(&dir, AgentSwitch::fixed(true, true));
    app.run("document.setText", json!({"text": "Seed"})).unwrap();
    app.session.path = Some(outside.clone());
    let mut h = crate::test_harness::builder().with_size(egui::vec2(1440.0, 900.0)).build_ui_state(
        |ui, a: &mut WordApp| {
            let ctx = ui.ctx().clone();
            crate::test_harness::logic(&ctx, a);
            a.ui(ui);
        },
        app,
    );
    let frames = |h: &mut egui_kittest::Harness<'_, WordApp>, n: usize| {
        for _ in 0..n {
            let ctx = h.ctx.clone();
            waraq::ui::shell::embed::before_input(&ctx, |out| h.state_mut().frame_input(out));
            h.step();
        }
    };
    frames(&mut h, 6);
    assert!(h.state().agent_roots().is_some(), "the agent link serves; link: {}", h.state().agent_link_json());
    let ctx = h.ctx.clone();
    h.state_mut().canvas.focus_page(&ctx);
    frames(&mut h, 4);
    let (req, _reply) = ControlRequest::new("ui.key", json!({"key": "S", "command": true}));
    let queued = control::handle(h.state_mut(), &ctx, &req);
    if let Reply::Done(v) = &queued {
        panic!("the key is queued, not answered: {v}");
    }
    frames(&mut h, 8);
    assert!(!outside.exists(), "the agent's Ctrl+S saved nothing outside its folder");

    h.state_mut().run("file.save", json!({})).unwrap();
    assert!(outside.is_file(), "the person's own save writes it");
}

/// The library's Agents page names another program's launcher in `agents.intro` and `agents.off`; the overlay in
/// `page` replaces both, so nothing on the drawn page says "Waraq Hub". If the library's id or English text ever
/// changes, the rows no longer match and this fails instead of the page silently showing the old words.
#[test]
fn the_agents_page_shows_waraq_words_not_the_launchers() {
    let dir = Folder::new("page");
    let mut a = linked(&dir, AgentSwitch::fixed(true, false));
    a.run("ui.backstage", json!({"value": true, "page": "options", "pane": "agents"})).unwrap();
    let mut h = crate::test_harness::builder().build_ui_state(
        |ui, app: &mut WordApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        a,
    );
    for _ in 0..4 {
        let ctx = h.ctx.clone();
        waraq::ui::shell::embed::before_input(&ctx, |out| h.state_mut().frame_input(out));
        h.step();
    }
    assert!(h.query_all_by_label_contains("Let AI agents use this window").next().is_some(), "the overlaid Agents words are shown");
    assert!(h.query_all_by_label_contains("Waraq Hub").next().is_none(), "no label on the Agents page names the launcher");
}
