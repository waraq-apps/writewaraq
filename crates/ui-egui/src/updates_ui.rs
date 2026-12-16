//! Software updates: the in-app update bar at start-up and Help ▸ Check for Updates with its dialogs on the
//! dialog host. Both ask waraqapps.com (with the Waraq Hub's identity, through `waraq-update-notice`), not
//! GitHub, and the Hub installs the update.

use crate::WordApp;

#[cfg(not(target_arch = "wasm32"))]
use waraq::ui::dialog::DialogResult;
#[cfg(not(target_arch = "wasm32"))]
use waraq::update::stack_dialogs::{CheckChoice, UpdateCheckDialog};
#[cfg(not(target_arch = "wasm32"))]
use waraq::update::updater::{Action, Status, Updater};

/// What the update flow keeps between passes: the updater and whether the check at start is on.
pub(crate) struct Runtime {
    #[cfg(not(target_arch = "wasm32"))]
    updater: Updater,
    /// The desktop app turns the check at start on; tests and the web build leave it off.
    #[cfg(not(target_arch = "wasm32"))]
    startup_check: bool,
    /// How many times the test stub answered a check (see `stub_update_check`).
    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(crate) stub_calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
}

impl Default for Runtime {
    fn default() -> Self {
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            updater: Updater::new(&crate::UPDATE_APP, env!("CARGO_PKG_VERSION")).with_translator(translate).with_source(site_check()),
            #[cfg(not(target_arch = "wasm32"))]
            startup_check: false,
            #[cfg(all(test, not(target_arch = "wasm32")))]
            stub_calls: Default::default(),
        }
    }
}

/// The update prompt's words in the interface language: waraq-update passes its English text and
/// the values of its `{name}` placeholders each time it draws.
#[cfg(not(target_arch = "wasm32"))]
fn translate(text: &str, args: &[(&str, &str)]) -> String {
    crate::i18n::fmt(crate::i18n::t(text), args)
}

impl WordApp {
    /// Whether the app asks for a newer release when it starts (off until the desktop app turns it on).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn set_startup_update_check(&mut self, on: bool) {
        self.updates_rt.startup_check = on;
    }

    /// Turns the self-update off for the rest of this process: no update is offered, and Help ▸
    /// Check for Updates says why. For a process that still carries another program's AppImage
    /// variables, which the update would take for this copy's file and replace (#5653).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn disable_self_update(&mut self) {
        let rt = &mut self.updates_rt;
        rt.startup_check = false;
        rt.updater = Updater::new(&crate::UPDATE_APP, env!("CARGO_PKG_VERSION")).with_translator(translate).with_source(refused_check());
    }

    /// The Nightly channel's rule: HubWaraq installs and replaces the nightly build, so
    /// this window never checks for, offers or starts one. Nightly-only text is English: it is not
    /// one of the stable catalogs' strings.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn use_launcher_updates(&mut self) {
        let rt = &mut self.updates_rt;
        rt.startup_check = false;
        rt.updater = Updater::new(&crate::UPDATE_APP, env!("CARGO_PKG_VERSION")).with_translator(translate).with_source(launcher_check());
    }

    /// Answers every update check with "up to date" instead of asking GitHub, so a test's result
    /// doesn't depend on the network or its rate limit (#7463).
    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(crate) fn stub_update_check(&mut self) {
        let rt = &mut self.updates_rt;
        rt.startup_check = false;
        let calls = rt.stub_calls.clone();
        rt.updater =
            Updater::new(&crate::UPDATE_APP, env!("CARGO_PKG_VERSION")).with_translator(translate).with_source(std::sync::Arc::new(move || {
                calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Ok(None)
            }));
    }

    /// Starts the helper of an update that is ready, so that it installs once the process has
    /// ended. Call it once the exit is certain, before a path that ends the process without
    /// dropping the app. Later calls do nothing.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn start_pending_update(&mut self) {
        self.updates_rt.updater.start_pending_update();
    }
}

/// The settings the site check, the update bar and the Hub link share.
#[cfg(not(target_arch = "wasm32"))]
fn site_config() -> waraq_update_notice::Config {
    waraq_update_notice::Config::new("write", env!("CARGO_PKG_VERSION"))
}

/// Help ▸ Check for Updates asks waraqapps.com now (the bar's daily rule does not hold it back) and gets what
/// the Hub would install. The release has no files: WriteWaraq never downloads the site's files itself; its
/// page is the site's, which [`run`] opens through the Hub.
#[cfg(not(target_arch = "wasm32"))]
fn site_check() -> waraq::update::updater::CheckSource {
    let cfg = site_config();
    std::sync::Arc::new(move || {
        let found = waraq_update_notice::ask_now(&cfg).map_err(waraq::update::CheckError::Failed)?;
        Ok(found.map(|u| waraq::update::Release {
            tag: format!("v{}", u.version),
            version: waraq::update::parse_version(&u.version),
            name: format!("WriteWaraq {}", u.version),
            html_url: waraq_update_notice::update_page(&cfg),
            notes: u.notes,
            ..Default::default()
        }))
    })
}

/// At start-up: when the Waraq Hub has already downloaded a newer version, hand over to it and exit, so the
/// person opens the new one. `true`: exit now.
#[cfg(not(target_arch = "wasm32"))]
pub fn restart_into_staged_update() -> bool {
    waraq_update_notice::restart_into_staged_update(&site_config())
}

impl WordApp {
    /// The update bar in its slot under the ribbon (`app/frame.rs`), when a newer version is known.
    /// Drawn with the shell's own notice (as the language-pack bar is), in the shared bar's words; a press does
    /// what the shared bar's buttons do (`UpdateBar::act`).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn update_bar_ui(&mut self, ui: &mut egui::Ui) {
        use waraq::ui::contract::{Props as _, Show as _};
        use waraq::ui::notices::{Notice, NoticeAction};
        use waraq_update_notice::ui::{BarAction, Lang};
        let lang = if crate::i18n::current().code() == "ar" { Lang::Ar } else { Lang::En };
        let Some(bar) = self.update_bar.as_mut() else { return };
        let Some(n) = bar.notice() else {
            // A Help ▸ Check for Updates running through the Hub: searching, up to date, or why not.
            if let Some((message, ok)) = waraq_update_notice::ui::status_words(lang, &bar.status()) {
                let mut notice = Notice::new(waraq::theme::variant::Tone::Info, message.to_string()).id_salt("updateCheck");
                if let Some(ok) = ok {
                    notice = notice.action(NoticeAction::new(ok).default_action());
                }
                if notice.show(ui).action == Some(0) {
                    bar.act(BarAction::Dismiss);
                }
            }
            return;
        };
        // With the Hub installed the words ask for a restart; without it, to open the download page.
        let (message, update, later) = bar.words(lang, &n);
        // The slot's body can run twice in a pass (measuring, then drawing): the notice is built each time.
        let out = Notice::new(waraq::theme::variant::Tone::Info, message)
            .action(NoticeAction::new(update).default_action())
            .action(NoticeAction::new(later))
            .id_salt("updateBar")
            .show(ui);
        match out.action {
            Some(0) if bar.primary_action() == BarAction::Restart => self.restart_for_update(ui.ctx()),
            Some(0) => bar.act(BarAction::UpdateNow),
            Some(1) => bar.act(BarAction::Later),
            _ => {}
        }
    }

    /// Restart now: quit as usual, so unsaved work is asked about (Cancel stays), and hand over to the
    /// Waraq Hub once the program is closing.
    #[cfg(not(target_arch = "wasm32"))]
    fn restart_for_update(&mut self, ctx: &egui::Context) {
        self.restarting_for_update = true;
        if self.quit() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// At exit: after Restart now, the Hub installs the update and opens the program again.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn hand_update_to_hub(&mut self) {
        if !std::mem::take(&mut self.restarting_for_update) {
            return;
        }
        if let Some(bar) = self.update_bar.as_ref() {
            waraq_update_notice::hand_to_hub(bar.config());
        }
    }
}

/// A check for updates that never finds one and gives the reason as its error, which Help ▸ Check
/// for Updates shows.
#[cfg(not(target_arch = "wasm32"))]
fn refused_check() -> waraq::update::updater::CheckSource {
    let why = tl!("Updates are off in this window: WriteWaraq was started with another program's AppImage settings. Start WriteWaraq from its own menu entry to update it.")
        .to_string();
    std::sync::Arc::new(move || Err(why.clone().into()))
}

/// A check whose only answer is that the Launcher owns this build's updates.
#[cfg(not(target_arch = "wasm32"))]
fn launcher_check() -> waraq::update::updater::CheckSource {
    let why = "Updates for WriteWaraq Nightly are managed by HubWaraq.".to_string();
    std::sync::Arc::new(move || Err(why.clone().into()))
}

/// Help ▸ Check for Updates. The result dialog opens from [`run`] while the updater has a status.
pub(crate) fn check(app: &mut WordApp) {
    // With the Hub installed it does the looking, and the bar says what it found. A check that is turned
    // off (Nightly, a refused self-update) has no bar and says why in the dialog, as before.
    #[cfg(not(target_arch = "wasm32"))]
    {
        let hub_checks = match (app.update_bar.as_mut(), app.ctx.as_ref()) {
            (Some(bar), Some(ctx)) => bar.check_now(ctx),
            _ => false,
        };
        if !hub_checks {
            app.updates_rt.updater.check_now();
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        let alert =
            waraq::ui::dialog::Alert::new(tl!("Check for Updates").to_string(), tl!("Update check is not supported in the web browser.").to_string());
        app.dialog_host.open(waraq::ui::dialog::HostedAlert::new(alert));
    }
}

/// Once per frame, before the UI: the check at start, and the updater's own work. The check at start is the
/// update bar's (once a day, in the background, silent offline): «حدّث الآن» opens the Waraq Hub, which installs
/// the update; «لاحقاً» hides the bar until the next version. The updater itself checks only when Help asks.
pub(crate) fn tick(app: &mut WordApp, ctx: &egui::Context) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if std::mem::take(&mut app.updates_rt.startup_check) {
            // What the last self-update came to (the result window shows it); no network.
            app.updates_rt.updater.read_last_update();
            if app.update_bar.is_none() {
                app.update_bar = Some(waraq_update_notice::ui::UpdateBar::start(site_config(), ctx));
            }
        }
        app.updates_rt.updater.tick(ctx);
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (app, ctx);
}

/// Once per frame, before the dialog host runs: the updater's prompt and the check-result dialog.
pub(crate) fn run(app: &mut WordApp) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        // An update starts, and a ready one asks the app to close, only while no work is unsaved.
        let can_start = !(app.session.dirty || app.save_unconfirmed() || app.printing.busy() || crate::panes::has_comment_drafts(app));
        let action = app.updates_rt.updater.run(&mut app.dialog_host, can_start);
        match action {
            // With the Hub the person is never sent to it or to the site: a downloaded update restarts into it,
            // else the Hub installs it by itself. Without the Hub the download page opens.
            Action::OpenUrl(url) if url == waraq_update_notice::update_page(&site_config()) && site_config().hub_installed() => {
                if waraq_update_notice::staged_update(&site_config()).is_some() {
                    if let Some(ctx) = app.ctx.clone() {
                        app.restart_for_update(&ctx);
                    }
                } else {
                    app.status_long(tl!("The Waraq Hub will download the update; it installs when you next open the program.").to_string());
                }
            }
            Action::OpenUrl(url) if waraq_update_notice::open_update(&site_config(), &url) => {}
            Action::OpenUrl(url) => {
                if let Some(ctx) = &app.ctx {
                    ctx.open_url(egui::OpenUrl::new_tab(url));
                }
            }
            // The whole app quits, every window included, and first asks about each document with
            // unsaved changes.
            Action::Close => {
                let _ = app.ask_before_quit();
            }
            _ => {}
        }
        sync_check_dialog(app, can_start);
    }
    #[cfg(target_arch = "wasm32")]
    let _ = app;
}

/// Shows the check-result dialog while the updater has a status (a manual check, or what the last
/// update came to), acts on its answer, and withdraws it when an update was found: the prompt
/// replaces it.
#[cfg(not(target_arch = "wasm32"))]
fn sync_check_dialog(app: &mut WordApp, can_start: bool) {
    let ctx = app.ctx.clone();
    let rt = &mut app.updates_rt;
    let host = &mut app.dialog_host;
    if let Some(answer) = host.take::<UpdateCheckDialog>() {
        match answer {
            DialogResult::Cancel | DialogResult::Ok(CheckChoice::Close) => rt.updater.dismiss_status(),
            DialogResult::Ok(CheckChoice::CheckNow | CheckChoice::CheckAgain) => rt.updater.check_now(),
            // The dialog closes, and the next pass's `run` asks the app to quit once nothing is unsaved.
            DialogResult::Ok(CheckChoice::RestartToUpdate) => {
                rt.updater.restart_to_update();
                rt.updater.dismiss_status();
            }
            DialogResult::Ok(CheckChoice::Update) => {
                rt.updater.request_install(can_start);
            }
            // Download is only offered with a release set on the dialog, which the app never sets: the prompt shows releases.
            _ => {}
        }
    }
    let status = rt.updater.status().clone();
    if matches!(status, Status::Idle) {
        if host.is_open::<UpdateCheckDialog>()
            && let Some(ctx) = &ctx
        {
            host.cancel::<UpdateCheckDialog>(ctx);
        }
        return;
    }
    if !host.is_open::<UpdateCheckDialog>() {
        host.open(UpdateCheckDialog::new(env!("CARGO_PKG_VERSION")));
    }
    if let Some(dialog) = host.get_mut::<UpdateCheckDialog>() {
        dialog.set_status(status);
        dialog.set_installing(rt.updater.is_installing());
        dialog.set_message(rt.updater.status_message());
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use waraq::update::stack_dialogs::UpdateCheckDialog;
    use waraq::update::updater::Status;

    /// With the self-update off, a startup check is never made, and Help ▸ Check for Updates (the
    /// command's own path) ends in the reason instead of a release to install (#5653).
    #[test]
    fn with_the_self_update_off_a_check_finds_nothing_and_says_why() {
        let mut app = crate::WordApp::new(writewaraq_engine::Session::new(writewaraq_doc::Document::new()), crate::Services::default());
        app.set_startup_update_check(true);
        app.disable_self_update();
        assert!(!app.updates_rt.startup_check, "no check at start");
        let ctx = egui::Context::default();
        super::check(&mut app);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while !matches!(app.updates_rt.updater.status(), Status::Failed(_)) {
            assert!(std::time::Instant::now() < deadline, "the check never ended: {:?}", app.updates_rt.updater.status());
            super::tick(&mut app, &ctx);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let status = app.updates_rt.updater.status();
        assert!(matches!(status, Status::Failed(why) if why.contains("another program's AppImage")), "{status:?}");
        assert!(!app.updates_rt.updater.prompt_open(), "no update offered");
    }

    /// The first start after an update reports what it came to without a menu click: the check at
    /// start reads the record, the result dialog opens on the dialog host by itself, and Esc closes
    /// it and clears the status.
    #[test]
    fn the_last_update_opens_the_result_window_until_it_is_closed() {
        let version = env!("CARGO_PKG_VERSION");
        // The files waraq-update writes for an installed update and for a failed one.
        let cases: [(&str, &str, fn(&Status) -> bool); 2] = [
            ("data/self-update-done.txt", version, |s| matches!(s, Status::Updated(v) if v == env!("CARGO_PKG_VERSION"))),
            ("data/logs/self-update-error.txt", "disk full", |s| matches!(s, Status::InstallFailed(why) if why == "disk full")),
        ];
        for (n, (file, text, expected)) in cases.into_iter().enumerate() {
            let root = std::env::temp_dir().join(format!("writewaraq-last-update-{n}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            let record = root.join(file);
            std::fs::create_dir_all(record.parent().unwrap()).unwrap();
            std::fs::write(&record, text).unwrap();
            let mut app = crate::WordApp::new(writewaraq_engine::Session::new(writewaraq_doc::Document::new()), crate::Services::default());
            app.updates_rt.updater = waraq::update::updater::Updater::new(&crate::UPDATE_APP, version)
                .with_source(std::sync::Arc::new(|| Ok(None)))
                .with_paths(waraq::update::Paths::under(&root))
                .with_pins_path(root.join("no-pins.toml"));
            app.set_startup_update_check(true);
            // The dialog host and its Escape need the framework runtime, installed before the first frame.
            let ctx = egui::Context::default();
            waraq::ui::shell::embed::install(&ctx, crate::test_harness::install_spec(), &crate::ui_fonts(crate::i18n::Lang::EN)).unwrap();
            ctx.run_ui(egui::RawInput::default(), |_| {}).drop_without_applying_deltas();
            let frame = |app: &mut crate::WordApp, events: Vec<egui::Event>| {
                let time = ctx.input(|i| i.time) + 0.05;
                let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1440.0, 900.0));
                let input = egui::RawInput { events, focused: true, time: Some(time), screen_rect: Some(screen), ..Default::default() };
                waraq::ui::shell::embed::before_input(&ctx, |out| app.frame_input(out));
                let mut out = ctx.run_ui(input, |ui| {
                    super::tick(app, ui.ctx());
                    super::run(app);
                    app.dialog_host.run(ui);
                });
                out.textures_delta.clear();
            };
            frame(&mut app, Vec::new());
            let status = app.updates_rt.updater.status();
            assert!(expected(status), "{file}: {status:?}");
            assert!(app.dialog_host.is_open::<UpdateCheckDialog>(), "{file}: the result dialog opens by itself");
            assert!(!record.exists(), "{file}: the record is read once");
            frame(&mut app, Vec::new());
            assert!(app.dialog_host.is_open::<UpdateCheckDialog>(), "{file}: the dialog stays open");
            let escape =
                egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE };
            frame(&mut app, vec![escape]);
            // The pass after the answer reads it.
            frame(&mut app, Vec::new());
            assert!(!app.dialog_host.is_open::<UpdateCheckDialog>(), "{file}: Esc closes the dialog");
            assert_eq!(app.updates_rt.updater.status(), &Status::Idle, "{file}: closing clears the status");
            frame(&mut app, Vec::new());
            assert!(!app.dialog_host.is_open::<UpdateCheckDialog>(), "{file}: the dialog stays closed");
            let _ = std::fs::remove_dir_all(&root);
        }
    }
}

/// The Nightly channel's rule: the Launcher owns its updates, so a check never reaches the network
/// and says why.
#[cfg(all(test, not(target_arch = "wasm32")))]
mod launcher_updates {
    #[test]
    fn a_nightly_check_never_reaches_the_network_and_names_the_launcher() {
        let error = super::launcher_check()().unwrap_err();
        assert!(error.to_string().contains("HubWaraq"), "{error}");
    }
}
