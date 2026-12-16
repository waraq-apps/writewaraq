//! Two pictures of the whole window, Arabic and English, drawn headless on CI for review.
//! Ignored by default: run with `--ignored` and `WARAQ_SCREENS_DIR` set.

use crate::WordApp;
use crate::i18n::Lang;

/// One picture of the whole window: `code` the interface language, `dark` the theme, `tab` the ribbon tab and
/// `dialog` a dialog to open before drawing, saved as `<name>.png`.
fn picture(code: &str, dark: bool, tab: &str, dialog: Option<&str>, name: &str, dir: &std::path::Path) {
    picture_with(code, dark, tab, dialog, None, name, dir);
}

/// File › Home with two recent documents, one pinned and one that is no longer there.
fn home_page(app: &mut WordApp) {
    let folder = std::env::temp_dir().join("writewaraq-screens-recent");
    std::fs::create_dir_all(&folder).expect("the folder");
    let there = folder.join("تقرير المشروع.docx");
    std::fs::write(&there, b"x").expect("the file");
    let gone = folder.join("خطاب رسمي.docx");
    app.ui.recent = vec![there.to_string_lossy().into_owned(), gone.to_string_lossy().into_owned()];
    app.ui.pinned = vec![there.to_string_lossy().into_owned()];
    let _ = app.run("ui.backstage", serde_json::json!({"value": true, "page": "home"}));
}

/// The window as an ended licence leaves it.
fn ended_licence(app: &mut WordApp) {
    let mut cfg = waraq_licence::Config::new("write", "0.0.0").policy(waraq_licence::LockPolicy::ReadOnly);
    cfg.data_dir = std::env::temp_dir().join("writewaraq-screens-licence");
    std::fs::create_dir_all(&cfg.data_dir).expect("the folder");
    let lic = waraq_licence::Licence::with_transport(cfg, std::sync::Arc::new(waraq_licence::net::NoNetwork));
    let gate = waraq_licence::ui::Gate::with_licence(std::sync::Arc::new(lic), waraq_licence::ui::AppName::new("WriteWaraq", "مستندات ورق"));
    app.licence = Some(gate);
}

/// [`picture`], with the update bar showing `update` (a newer version) when given.
fn picture_with(code: &str, dark: bool, tab: &str, dialog: Option<&str>, update: Option<&str>, name: &str, dir: &std::path::Path) {
    picture_set(code, dark, tab, dialog, update, |_| {}, name, dir);
}

/// [`picture_with`], after `setup` has put the window in the state to picture.
#[allow(clippy::too_many_arguments)]
fn picture_set(
    code: &str,
    dark: bool,
    tab: &str,
    dialog: Option<&str>,
    update: Option<&str>,
    setup: impl FnOnce(&mut WordApp),
    name: &str,
    dir: &std::path::Path,
) {
    let lang = Lang::from_code(code).unwrap_or_else(|| panic!("no {code} catalog: set WARAQ_I18N_DIR"));
    crate::i18n::apply_language(lang);
    let session = writewaraq_engine::Session::new(writewaraq_engine::sample::sample_document());
    let host = waraq::host::Host::builder(crate::app_for(&lang)).i18n(crate::i18n::catalogs()).lang(lang.waraq_lang()).build();
    let mut app = WordApp::new(session, Default::default()).with_host(std::sync::Arc::new(host));
    app.ui.language = code.into();
    app.stub_update_check();
    if let Some(v) = update {
        let mut cfg = waraq_update_notice::Config::new("write", "0.20.3");
        cfg.data_dir = std::env::temp_dir().join("writewaraq-screens-update-notice");
        app.update_bar = Some(waraq_update_notice::ui::UpdateBar::with_notice(cfg, Some(waraq_update_notice::Notice { version: v.into() })));
    }
    let _ = app.run("ui.theme", serde_json::json!({"value": if dark { "dark" } else { "light" }}));
    let _ = app.run("ui.tab", serde_json::json!({"tab": tab}));
    setup(&mut app);
    // The licence card is waraq-licence's: its two fields have no accessible name, which the harness
    // would refuse. The check stays on for every picture of the program's own screens.
    let checked = app.licence.is_none();
    let mut h = crate::test_harness::builder_with_fonts(move || crate::ui_fonts(lang))
        .with_size(egui::vec2(1440.0, 900.0))
        .with_accessibility_check(checked)
        .build_eframe(|_| app);
    // Fonts install and pages render over the first frames.
    for _ in 0..40 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    if let Some(dialog) = dialog {
        let _ = h.state_mut().run("ui.dialog", serde_json::json!({"name": dialog}));
        for _ in 0..20 {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
    let image = h.render().expect("the window renders");
    image.save(dir.join(format!("{name}.png"))).expect("the picture is saved");
}

#[test]
#[ignore = "writes pictures for review"]
fn interface_screens() {
    let dir = std::path::PathBuf::from(std::env::var_os("WARAQ_SCREENS_DIR").expect("WARAQ_SCREENS_DIR"));
    std::fs::create_dir_all(&dir).expect("the folder");
    picture("ar", false, "Home", None, "interface-ar", &dir);
    picture("en", false, "Home", None, "interface-en", &dir);
    picture("ar", false, "Insert", None, "ar-light-insert", &dir);
    picture("ar", true, "Home", None, "ar-dark-home", &dir);
    picture("ar", true, "Insert", None, "ar-dark-insert", &dir);
    picture("ar", false, "Home", Some("customizeKeyboard"), "ar-shortcuts", &dir);
    picture_with("ar", false, "Home", None, Some("0.20.4"), "ar-update-bar", &dir);
    picture_with("ar", true, "Home", None, Some("0.20.4"), "ar-dark-update-bar", &dir);
    picture_with("en", false, "Home", None, Some("0.20.4"), "en-update-bar", &dir);
    picture_set("ar", false, "Home", None, None, home_page, "ar-home-screen", &dir);
    picture_set("ar", true, "Home", None, None, home_page, "ar-dark-home-screen", &dir);
    picture_set("en", false, "Home", None, None, home_page, "en-home-screen", &dir);
    picture_set("ar", false, "Home", None, None, ended_licence, "ar-licence-ended", &dir);
}
