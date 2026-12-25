//! Two pictures of the whole window, Arabic and English, drawn headless on CI for review.
//! Ignored by default: run with `--ignored` and `WARAQ_SCREENS_DIR` set.
//!
//! CI splits the set over parallel jobs: `WARAQ_SCREENS_SHARD` (0-based) of `WARAQ_SCREENS_SHARDS` takes the pictures
//! whose name hashes to it. `WARAQ_SCREENS_ONLY` (comma-separated name beginnings, or `all`) keeps only the pictures of
//! the areas a change touched; `popups` stands for the popup pictures.

use crate::WordApp;
use crate::i18n::Lang;

/// Whether this job takes the picture `name`: it is in the areas asked for and hashes to this job's share.
fn wanted(name: &str) -> bool {
    let var = |key: &str| std::env::var(key).ok().filter(|v| !v.trim().is_empty());
    if let Some(only) = var("WARAQ_SCREENS_ONLY")
        && only.trim() != "all"
        && !only.split(',').map(str::trim).filter(|p| !p.is_empty()).any(|p| name.starts_with(p))
    {
        return false;
    }
    let number = |key: &str| var(key).and_then(|v| v.trim().parse::<u64>().ok());
    match (number("WARAQ_SCREENS_SHARD"), number("WARAQ_SCREENS_SHARDS")) {
        (Some(shard), Some(shards)) if shards > 1 => {
            // FNV-1a: the same share on every run, so a picture's job is stable.
            let hash = name.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
            hash % shards == shard
        }
        _ => true,
    }
}

/// One picture of the whole window: `code` the interface language, `dark` the theme, `tab` the ribbon tab and
/// `dialog` a dialog to open before drawing, saved as `<name>.png`.
fn picture(code: &str, dark: bool, tab: &str, dialog: Option<&str>, name: &str, dir: &std::path::Path) {
    picture_with(code, dark, tab, dialog, None, name, dir);
}

/// File › Home with two recent documents, one pinned and one that is no longer there.
fn home_page(app: &mut WordApp) {
    // Under the user's own folder, as a person's files sit: the list shows "Documents » Reports", never the
    // build machine's temporary folder (RUNNER~1 » AppData » Local » Temp).
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map_or_else(std::env::temp_dir, std::path::PathBuf::from);
    let folder = home.join("Documents").join("Reports");
    std::fs::create_dir_all(&folder).expect("the folder");
    let there = folder.join("تقرير المشروع.docx");
    std::fs::write(&there, b"x").expect("the file");
    let gone = home.join("Documents").join("Letters").join("خطاب رسمي.docx");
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
    let gate = waraq_licence::ui::Gate::with_licence(std::sync::Arc::new(lic), waraq_licence::ui::AppName::new("WriteWaraq", "كتابة ورق"));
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
    shoot(code, dark, tab, dialog, update, setup, (egui::vec2(1440.0, 900.0), 1.0), name, dir);
}

/// One picture at `screen` = (the window's size in points, the display scale). The review set uses a
/// 1920 × 1080 screen at 100% and at 150%.
#[allow(clippy::too_many_arguments)]
fn shoot(
    code: &str,
    dark: bool,
    tab: &str,
    dialog: Option<&str>,
    update: Option<&str>,
    setup: impl FnOnce(&mut WordApp),
    screen: (egui::Vec2, f32),
    name: &str,
    dir: &std::path::Path,
) {
    if !wanted(name) {
        return;
    }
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
    // The dialogs are the shared library's, and some of their fields have no accessible name yet.
    let checked = app.licence.is_none() && !["dialog-", "save-prompt-", "qat-menu-", "account-", "styles-more-"].iter().any(|p| name.starts_with(p));
    let mut h = crate::test_harness::builder_with_fonts(move || crate::ui_fonts(lang))
        .with_size(screen.0)
        // A clash of two widgets' ids draws a flame; the picture shows it for review instead of the test dying.
        .allow_missing_glyphs()
        .with_pixels_per_point(screen.1)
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
    // The title bar's ••• menu opens through a click on its button.
    if name.starts_with("qat-menu-") {
        use egui_kittest::kittest::{By, NodeT, Queryable};
        let label = crate::i18n::t("Customize Quick Access Toolbar").to_string();
        let at = h.query_all(By::new().role(egui::accesskit::Role::Button).label(&label)).next().map(|n| n.rect().center());
        if let Some(at) = at {
            for pressed in [true, false] {
                h.event(egui::Event::PointerMoved(at));
                h.event(egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() });
                h.step();
            }
            for _ in 0..20 {
                h.step();
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
    }
    // The Styles gallery's More list opens through a click on the gallery's own More button.
    if name.starts_with("styles-more-") {
        use egui_kittest::kittest::{By, NodeT, Queryable};
        let gallery = crate::i18n::t("Styles").to_string();
        let more = crate::i18n::t("More").to_string();
        let area = h.query_all(By::new().role(egui::accesskit::Role::RadioGroup).label(&gallery)).next().map(|n| n.rect());
        let at = area.and_then(|area| {
            h.query_all(By::new().role(egui::accesskit::Role::Button).label(&more)).map(|n| n.rect()).find(|r| area.contains_rect(*r)).map(|r| r.center())
        });
        let at = at.unwrap_or_else(|| panic!("{name}: the Styles gallery's More button"));
        for pressed in [true, false] {
            h.event(egui::Event::PointerMoved(at));
            h.event(egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() });
            h.step();
        }
        for _ in 0..20 {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
    // The right-click menu opens at the caret once the page is laid out.
    if name.starts_with("menu-") {
        let _ = h.state_mut().run("ui.contextMenu", serde_json::json!({}));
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
    // Every Backstage page, to set beside Word's.
    let pages: [(&str, fn(&mut WordApp)); 8] = [
        ("new", |a: &mut WordApp| {
            let _ = a.run("ui.backstage", serde_json::json!({"value": true, "page": "new"}));
        }),
        ("open", |a: &mut WordApp| {
            let _ = a.run("ui.backstage", serde_json::json!({"value": true, "page": "open"}));
        }),
        ("info", |a: &mut WordApp| {
            let _ = a.run("ui.backstage", serde_json::json!({"value": true, "page": "info"}));
        }),
        ("saveAs", |a: &mut WordApp| {
            let _ = a.run("ui.backstage", serde_json::json!({"value": true, "page": "saveAs"}));
        }),
        ("print", |a: &mut WordApp| {
            let _ = a.run("ui.backstage", serde_json::json!({"value": true, "page": "print"}));
        }),
        ("export", |a: &mut WordApp| {
            let _ = a.run("ui.backstage", serde_json::json!({"value": true, "page": "export"}));
        }),
        ("account", |a: &mut WordApp| {
            let _ = a.run("ui.backstage", serde_json::json!({"value": true, "page": "account"}));
        }),
        ("options", |a: &mut WordApp| {
            let _ = a.run("ui.backstage", serde_json::json!({"value": true, "page": "options"}));
        }),
    ];
    for code in ["ar", "en"] {
        for (page, setup) in pages {
            picture_set(code, false, "Home", None, None, setup, &format!("backstage-{page}-{code}"), &dir);
        }
    }
}

/// File › Options.
fn settings_page(app: &mut WordApp) {
    let _ = app.run("ui.backstage", serde_json::json!({"value": true, "page": "options"}));
}

/// File › Account.
fn account_page(app: &mut WordApp) {
    let _ = app.run("ui.backstage", serde_json::json!({"value": true, "page": "account"}));
}

/// Closing a document with unsaved changes: the save prompt.
fn save_prompt(app: &mut WordApp) {
    app.session.dirty = true;
    let _ = app.run("file.close", serde_json::json!({}));
}

/// The window as it opens.
const DIALOGS: [&str; 20] = [
    "font",
    "paragraph",
    "tabs",
    "borders",
    "columns",
    "pageSetup",
    "insertTable",
    "tableProperties",
    "find",
    "replace",
    "goto",
    "bookmark",
    "link",
    "symbol",
    "wordCount",
    "manageStyles",
    "newStyle",
    "defineBullet",
    "pageNumbers",
    "trackChangesOptions",
];

/// The caret in a table cell, for Table Properties.
fn select_cell(app: &mut WordApp) {
    let _ = app.run("select.text", serde_json::json!({"text": "Etching press"}));
}

/// A few words of body text selected, for the right-click menu.
fn select_body(app: &mut WordApp) {
    let _ = app.run("select.text", serde_json::json!({"text": "print shop"}));
}

/// The same inside a bulleted paragraph.
fn select_list(app: &mut WordApp) {
    let _ = app.run("select.text", serde_json::json!({"text": "Clean as you go"}));
}

fn nothing(_: &mut WordApp) {}

/// A small mail-merge list, for the Recipient List.
fn load_recipients(app: &mut WordApp) {
    // An Arabic user's list is in Arabic: its names and its field names.
    let csv = if crate::i18n::t("City") == "City" {
        "Title,First Name,Last Name,City\nDr,Mara,Okafor,Dammam\nMr,Theo,Park,Riyadh\nMs,Ines,Romero,Khobar"
    } else {
        "اللقب,الاسم الأول,اسم العائلة,المدينة\nد.,سارة,العتيبي,الدمام\nأ.,خالد,الشهري,الرياض\nأ.,نورة,القحطاني,الخبر"
    };
    let _ = app.run("mailings.recipients", serde_json::json!({"csv": csv}));
}

/// The review set of the design gate: home, settings, About, every
/// ribbon tab and the right-click menu (body text and a list), each in Arabic and English, light and dark, at 100% and at 150%, on a 1920 × 1080 screen.
#[test]
#[ignore = "writes pictures for review"]
fn gate_screens() {
    let dir = std::path::PathBuf::from(std::env::var_os("WARAQ_SCREENS_DIR").expect("WARAQ_SCREENS_DIR")).join("gate");
    std::fs::create_dir_all(&dir).expect("the folder");
    type Setup = fn(&mut WordApp);
    // (scene, ribbon tab, dialog, set-up)
    let scenes: [(&str, &str, Option<&str>, Setup); 21] = [
        ("home", "Home", None, home_page),
        ("settings", "Home", None, settings_page),
        ("account", "Home", None, account_page),
        ("save-prompt", "Home", None, save_prompt),
        // The title bar's ••• menu (Customize Quick Access Toolbar).
        ("qat-menu", "Home", None, nothing),
        ("about", "Home", Some("about"), nothing),
        ("ribbon", "Home", None, nothing),
        ("ribbon-insert", "Insert", None, nothing),
        ("ribbon-draw", "Draw", None, nothing),
        ("ribbon-design", "Design", None, nothing),
        ("ribbon-layout", "Layout", None, nothing),
        ("ribbon-references", "References", None, nothing),
        ("ribbon-mailings", "Mailings", None, nothing),
        ("ribbon-review", "Review", None, nothing),
        ("ribbon-view", "View", None, nothing),
        ("ribbon-help", "Help", None, nothing),
        ("menu-body", "Home", None, select_body),
        ("menu-list", "Home", None, select_list),
        ("dialog-recipients", "Mailings", Some("recipientList"), load_recipients),
        // Insert › Chart: the gallery of chart types, the shared set's `chart_type_*` pictures.
        ("chart-gallery", "Insert", Some("insertChart"), select_body),
        // Home › Styles › More: the whole list of quick styles, its samples at their own proportions (0.20.15's gate).
        ("styles-more", "Home", None, nothing),
    ];
    for (code, dark, (percent, screen)) in [
        ("ar", false, (100, (egui::vec2(1920.0, 1080.0), 1.0))),
        ("ar", false, (150, (egui::vec2(1280.0, 720.0), 1.5))),
        ("ar", true, (100, (egui::vec2(1920.0, 1080.0), 1.0))),
        ("ar", true, (150, (egui::vec2(1280.0, 720.0), 1.5))),
        ("en", false, (100, (egui::vec2(1920.0, 1080.0), 1.0))),
        ("en", false, (150, (egui::vec2(1280.0, 720.0), 1.5))),
        ("en", true, (100, (egui::vec2(1920.0, 1080.0), 1.0))),
        ("en", true, (150, (egui::vec2(1280.0, 720.0), 1.5))),
    ] {
        for (scene, tab, dialog, setup) in scenes {
            let name = format!("{scene}-{code}-{}-{percent}", if dark { "dark" } else { "light" });
            shoot(code, dark, tab, dialog, None, setup, screen, &name, &dir);
        }
        // The update notice, as a newer version shows it.
        let name = format!("update-notice-{code}-{}-{percent}", if dark { "dark" } else { "light" });
        shoot(code, dark, "Home", None, Some("0.20.15"), nothing, screen, &name, &dir);
        // Every main dialog, to set beside Word's.
        for dialog in DIALOGS {
            let setup: Setup = if dialog == "tableProperties" { select_cell } else { select_body };
            let name = format!("dialog-{dialog}-{code}-{}-{percent}", if dark { "dark" } else { "light" });
            shoot(code, dark, "Home", Some(dialog), None, setup, screen, &name, &dir);
        }
    }
    // The Home tab at 125% as well (a 1536-point window), light and dark, to set beside 0.20.12's: the Clipboard and
    // Editing words and the style names at the third common display scale.
    for code in ["ar", "en"] {
        for dark in [false, true] {
            let name = format!("ribbon-{code}-{}-125", if dark { "dark" } else { "light" });
            shoot(code, dark, "Home", None, None, nothing, (egui::vec2(1536.0, 864.0), 1.25), &name, &dir);
        }
    }
}

/// D5: Layout › Paragraph's Indent and Spacing fields, cut from the window and enlarged three times, so the review sees
/// the digits' face (no slashed zero), the values as Word writes them and the step arrows: `zoom-number-fields-…png`.
#[test]
#[ignore = "writes pictures for review"]
fn number_field_screens() {
    use egui_kittest::kittest::{By, NodeT, Queryable};
    let dir = std::path::PathBuf::from(std::env::var_os("WARAQ_SCREENS_DIR").expect("WARAQ_SCREENS_DIR")).join("gate");
    std::fs::create_dir_all(&dir).expect("the folder");
    for code in ["en", "ar"] {
        for dark in [false, true] {
            for (percent, screen) in [(100, (egui::vec2(1920.0, 1080.0), 1.0_f32)), (150, (egui::vec2(1280.0, 720.0), 1.5))] {
                let mode = if dark { "dark" } else { "light" };
                let name = format!("zoom-number-fields-{code}-{mode}-{percent}");
                if !wanted(&name) {
                    continue;
                }
                let lang = Lang::from_code(code).unwrap_or_else(|| panic!("no {code} catalog: set WARAQ_I18N_DIR"));
                crate::i18n::apply_language(lang);
                let session = writewaraq_engine::Session::new(writewaraq_engine::sample::sample_document());
                let host = waraq::host::Host::builder(crate::app_for(&lang)).i18n(crate::i18n::catalogs()).lang(lang.waraq_lang()).build();
                let mut app = WordApp::new(session, Default::default()).with_host(std::sync::Arc::new(host));
                app.ui.language = code.into();
                app.stub_update_check();
                let _ = app.run("ui.theme", serde_json::json!({"value": mode}));
                let _ = app.run("ui.tab", serde_json::json!({"tab": "Layout"}));
                let mut h = crate::test_harness::builder_with_fonts(move || crate::ui_fonts(lang))
                    .with_size(screen.0)
                    .allow_missing_glyphs()
                    .with_pixels_per_point(screen.1)
                    .with_accessibility_check(false)
                    .build_eframe(|_| app);
                for _ in 0..40 {
                    h.step();
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                // The four fields' extent, and a margin round it for their captions and headings.
                let fields: Vec<egui::Rect> = h
                    .query_all(By::new())
                    .filter(|n| n.accesskit_node().value().is_some() && n.rect().top() > 50.0 && n.rect().bottom() < 170.0)
                    .map(|n| n.rect())
                    .collect();
                let Some(area) = fields.into_iter().reduce(|a, b| a.union(b)) else { continue };
                let area = area.expand2(egui::vec2(90.0, 30.0));
                let image = h.render().expect("the window renders");
                let px = |v: f32| (v * screen.1).max(0.0).round() as u32;
                let (x, y) = (px(area.left()).min(image.width() - 1), px(area.top()).min(image.height() - 1));
                let (w, hgt) = (px(area.width()).min(image.width() - x), px(area.height()).min(image.height() - y));
                let cut = image::imageops::crop_imm(&image, x, y, w, hgt).to_image();
                let big = image::imageops::resize(&cut, w * 3, hgt * 3, image::imageops::FilterType::Nearest);
                big.save(dir.join(format!("{name}.png"))).expect("the picture is saved");
            }
        }
    }
}

/// Every ribbon drop-down (M10), opened by a real click and pictured, saved as
/// `menu-<tab>-<button>-<lang>-<mode>-<percent>.png` in `gate`: on every tab, each button the ribbon marks as opening a
/// popup (AccessKit's has-popup), in Arabic and English, light and dark, at 100% and at 150%. A button is named by its
/// English label, so the Arabic picture of a menu sits beside the English one.
#[test]
#[ignore = "writes pictures for review"]
fn dropdown_screens() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::{NodeT, Queryable};
    type H = egui_kittest::Harness<'static, WordApp>;

    /// The ribbon's body, between the tab strip and the ruler, in points.
    const BODY: std::ops::RangeInclusive<f32> = 56.0..=165.0;
    /// (tab, set-up) for every tab with its own menus; a contextual tab shows once its object is selected (each insert
    /// leaves the new object selected), the table tabs once a table holds the caret.
    type Setup = fn(&mut WordApp);
    fn table(app: &mut WordApp) {
        let _ = app.run("insert.table", serde_json::json!({"rows": 2, "cols": 2}));
    }
    fn picture_selected(app: &mut WordApp) {
        let _ = app.run("insert.picture", serde_json::json!({"data": crate::ribbon::tests::png_data(), "width": 160}));
    }
    fn shape(app: &mut WordApp) {
        let _ = app.run("insert.shape", serde_json::json!({"kind": "rectangle", "width": 100, "height": 60}));
    }
    fn smart_art(app: &mut WordApp) {
        let _ = app.run("insert.smartArt", serde_json::json!({"layout": "process"}));
    }
    fn chart(app: &mut WordApp) {
        let _ = app.run("insert.chart", serde_json::json!({"type": "column"}));
    }
    fn equation(app: &mut WordApp) {
        let _ = app.run("insert.equation", serde_json::json!({}));
    }
    let tabs: [(&str, Setup); 17] = [
        ("Home", nothing),
        ("Insert", nothing),
        ("Draw", nothing),
        ("Design", nothing),
        ("Layout", nothing),
        ("References", nothing),
        ("Mailings", nothing),
        ("Review", nothing),
        ("View", nothing),
        ("Help", nothing),
        ("Table Design", table),
        ("Table Layout", table),
        ("Picture Format", picture_selected),
        ("Shape Format", shape),
        ("SmartArt Design", smart_art),
        ("Chart Design", chart),
        ("Equation", equation),
    ];

    fn harness(code: &str, dark: bool, tab: &str, setup: Setup, screen: (egui::Vec2, f32)) -> H {
        let lang = Lang::from_code(code).unwrap_or_else(|| panic!("no {code} catalog: set WARAQ_I18N_DIR"));
        crate::i18n::apply_language(lang);
        let session = writewaraq_engine::Session::new(writewaraq_engine::sample::sample_document());
        let host = waraq::host::Host::builder(crate::app_for(&lang)).i18n(crate::i18n::catalogs()).lang(lang.waraq_lang()).build();
        let mut app = WordApp::new(session, Default::default()).with_host(std::sync::Arc::new(host));
        app.ui.language = code.into();
        app.stub_update_check();
        let _ = app.run("ui.theme", serde_json::json!({"value": if dark { "dark" } else { "light" }}));
        setup(&mut app);
        let _ = app.run("ui.tab", serde_json::json!({"tab": tab}));
        let mut h: H = crate::test_harness::builder_with_fonts(move || crate::ui_fonts(lang))
            .with_size(screen.0)
            .allow_missing_glyphs()
            .with_pixels_per_point(screen.1)
            .with_accessibility_check(false)
            .build_eframe(|_| app);
        for _ in 0..40 {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        h
    }
    /// The ribbon's drop-down buttons, in reading order: (label, where to click). Two sources, so none is missed:
    /// the app's own menu buttons (each notes its place for tests) and the library's split buttons, which say they
    /// open a popup. A split button is clicked on its arrow (its bottom when stacked, its trailing side when in a
    /// row), never its main part, which would run the command instead.
    fn dropdowns(h: &mut H, rtl: bool) -> Vec<(String, egui::Pos2)> {
        // Every place a menu button was drawn since the window opened: a tab's groups are not drawn again on every
        // frame, so the list is read whole, never cleared first. Places from a sizing pass or an older layout match
        // no button on screen and are dropped.
        let openers = egui::Id::new("writewaraq.testOpeners");
        let rects = h.ctx.data(|d| d.get_temp::<Vec<egui::Rect>>(openers)).unwrap_or_default();
        let buttons: Vec<(String, egui::Rect, bool)> = h
            .query_all_by_role(Role::Button)
            .map(|n| (n.accesskit_node().label().unwrap_or_default().to_string(), n.rect(), n.accesskit_node().has_popup().is_some()))
            .collect();
        let same = |a: egui::Rect, b: egui::Rect| (a.min - b.min).length() < 2.0 && (a.max - b.max).length() < 2.0;
        let mut found: Vec<(String, egui::Pos2)> = Vec::new();
        for rect in rects.iter().filter(|r| BODY.contains(&r.center().y)) {
            let Some((label, button, _)) = buttons.iter().find(|(_, b, _)| same(*b, *rect)) else { continue };
            if !found.iter().any(|(_, f)| button.contains(*f)) {
                found.push((label.clone(), button.center()));
            }
        }
        for (label, rect, popup) in &buttons {
            if !popup || !BODY.contains(&rect.center().y) || found.iter().any(|(_, f)| rect.contains(*f)) {
                continue;
            }
            // A split button whose arrow is its own node ("Font Color options") is clicked through that node.
            let arrow_name = format!("{label} options");
            if buttons.iter().any(|(l, r, _)| *l == arrow_name && r.intersects(*rect)) {
                continue;
            }
            let at = if rect.height() > 40.0 {
                egui::pos2(rect.center().x, rect.max.y - 5.0)
            } else if rtl {
                egui::pos2(rect.min.x + 5.0, rect.center().y)
            } else {
                egui::pos2(rect.max.x - 5.0, rect.center().y)
            };
            found.push((label.clone(), at));
        }
        found.sort_by(|a, b| a.1.x.total_cmp(&b.1.x).then(a.1.y.total_cmp(&b.1.y)));
        if rtl {
            found.reverse();
        }
        found
    }
    /// The popups drawn over the window.
    fn popups(h: &H) -> usize {
        h.ctx.memory(|m| m.areas().visible_layer_ids().into_iter().filter(|l| l.order == egui::Order::Foreground).count())
    }
    fn slug(label: &str) -> String {
        let s: String = label.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
        let s = s.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
        s.strip_suffix("-options").map_or(s.clone(), str::to_owned)
    }
    fn click_at(h: &mut H, at: egui::Pos2) {
        for pressed in [true, false] {
            h.event(egui::Event::PointerMoved(at));
            h.event(egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() });
            h.step();
        }
        for _ in 0..8 {
            h.step();
        }
    }

    let dir = std::path::PathBuf::from(std::env::var_os("WARAQ_SCREENS_DIR").expect("WARAQ_SCREENS_DIR")).join("gate");
    std::fs::create_dir_all(&dir).expect("the folder");
    let screens = [(100, (egui::vec2(1920.0, 1080.0), 1.0)), (150, (egui::vec2(1280.0, 720.0), 1.5))];
    for (tab, setup) in tabs {
        let tab_slug = slug(tab);
        for (percent, screen) in screens {
            // The English labels of this tab's menus at this size, in reading order. An Arabic button takes the name of
            // the English one whose label translates to its own; matching by order named menus wrongly where the two
            // languages found a different number of buttons or ordered stacked ones differently. The English ribbon is
            // read before the Arabic window opens: opening one sets the interface language for both.
            let mut names: Option<Vec<String>> = None;
            for code in ["en", "ar"] {
                for dark in [false, true] {
                    let mode = if dark { "dark" } else { "light" };
                    // One job takes a tab's pictures at one language, mode and size: the share is decided once.
                    if !wanted(&format!("menu-{tab_slug}-{code}-{mode}-{percent}")) {
                        continue;
                    }
                    if names.is_none() && code == "ar" {
                        names = Some(dropdowns(&mut harness("en", false, tab, setup, screen), false).into_iter().map(|(label, _)| label).collect());
                    }
                    let mut h = harness(code, dark, tab, setup, screen);
                    let found = dropdowns(&mut h, code == "ar");
                    if names.is_none() {
                        names = Some(found.iter().map(|(label, _)| label.clone()).collect());
                    }
                    let english = names.as_deref().unwrap_or_default();
                    let lang = crate::i18n::current();
                    // An English label as this language shows it ("Font Color options" is its button's name and the
                    // word for options).
                    let shown = |en: &str| -> String {
                        match en.strip_suffix(" options") {
                            Some(base) => crate::i18n::tr(lang, base).to_string(),
                            None => crate::i18n::tr(lang, en).to_string(),
                        }
                    };
                    let mut taken = vec![false; english.len()];
                    let mut used: Vec<String> = Vec::new();
                    for (i, (label, at)) in found.iter().enumerate() {
                        let by_label = english.iter().enumerate().position(|(j, en)| {
                            let s = shown(en);
                            !taken[j] && (*label == s || (en.ends_with(" options") && label.starts_with(&s)))
                        });
                        let j = by_label.or_else(|| (i < english.len() && !taken[i]).then_some(i));
                        let mut button = j.map(|j| slug(&english[j])).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("{i}-{}", slug(label)));
                        if let Some(j) = j {
                            taken[j] = true;
                        }
                        // A menu named twice in a tab (two Borders buttons) keeps its place in the name.
                        if used.contains(&button) {
                            button = format!("{button}-{i}");
                        }
                        used.push(button.clone());
                        click_at(&mut h, *at);
                        let name = format!("menu-{tab_slug}-{button}-{code}-{mode}-{percent}");
                        // A click that opened nothing leaves no picture: the list of misses goes to the log.
                        if popups(&h) == 0 {
                            eprintln!("{name}: no menu opened at {at:?}");
                            continue;
                        }
                        h.render().expect("the window renders").save(dir.join(format!("{name}.png"))).expect("the picture is saved");
                        for _ in 0..2 {
                            h.key_press(egui::Key::Escape);
                            for _ in 0..4 {
                                h.step();
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The popup rules, each pictured and checked through real clicks: one dropdown at a time, a click outside only
/// closes, one context menu, and Escape.
#[test]
#[ignore = "writes pictures for review"]
fn popup_screens() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::{By, NodeT, Queryable};
    type H = egui_kittest::Harness<'static, WordApp>;

    fn steps(h: &mut H) {
        for _ in 0..10 {
            h.step();
        }
    }
    fn click_at(h: &mut H, at: egui::Pos2, button: egui::PointerButton) {
        for pressed in [true, false] {
            h.event(egui::Event::PointerMoved(at));
            h.event(egui::Event::PointerButton { pos: at, button, pressed, modifiers: Default::default() });
            h.step();
        }
        steps(h);
    }
    fn click(h: &mut H, name: &str) {
        let at = h.query_all(By::new().role(Role::Button).label(name)).next().unwrap_or_else(|| panic!("a button named {name}")).rect().center();
        click_at(h, at, egui::PointerButton::Primary);
    }
    fn rows(h: &H, label: &'static str) -> usize {
        h.query_all(By::new().predicate(move |n| {
            matches!(n.role(), Role::MenuItem | Role::MenuItemRadio | Role::MenuItemCheckBox) && n.label().is_some_and(|l| l.contains(label))
        }))
        .count()
    }
    fn save(h: &mut H, dir: &std::path::Path, name: &str) {
        h.render().expect("the window renders").save(dir.join(format!("{name}.png"))).expect("the picture is saved");
    }

    // The popup pictures are one sequence of clicks: one job takes them all.
    if !wanted("popups") {
        return;
    }
    let dir = std::path::PathBuf::from(std::env::var_os("WARAQ_SCREENS_DIR").expect("WARAQ_SCREENS_DIR")).join("popups");
    std::fs::create_dir_all(&dir).expect("the folder");
    let lang = Lang::from_code("en").expect("the English catalog");
    crate::i18n::apply_language(lang);
    let host = waraq::host::Host::builder(crate::app_for(&lang)).i18n(crate::i18n::catalogs()).lang(lang.waraq_lang()).build();
    let session = writewaraq_engine::Session::new(writewaraq_engine::sample::sample_document());
    let mut app = WordApp::new(session, Default::default()).with_host(std::sync::Arc::new(host));
    app.ui.language = "en".into();
    app.stub_update_check();
    let _ = app.run("ui.tab", serde_json::json!({"tab": "Layout"}));
    let mut h: H = crate::test_harness::builder_with_fonts(move || crate::ui_fonts(lang))
        .with_size(egui::vec2(1920.0, 1000.0))
        .allow_missing_glyphs()
        .with_accessibility_check(false)
        .build_eframe(|_| app);
    for _ in 0..40 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    click(&mut h, "Size");
    save(&mut h, &dir, "1a-size-open");
    assert!(rows(&h, "Letter") > 0, "Size opens");
    click(&mut h, "Columns");
    save(&mut h, &dir, "1b-then-columns");
    assert_eq!(rows(&h, "Letter"), 0, "Size closes");
    assert!(rows(&h, "Three") > 0, "and Columns opens on that one click");

    h.key_press(egui::Key::Escape);
    steps(&mut h);
    click(&mut h, "Columns");
    assert!(rows(&h, "Three") > 0, "Columns opens");
    save(&mut h, &dir, "4a-columns-open");
    h.key_press(egui::Key::Escape);
    steps(&mut h);
    save(&mut h, &dir, "4b-after-escape");
    assert_eq!(rows(&h, "Three"), 0, "Escape closes it");

    let _ = h.state_mut().run("ui.tab", serde_json::json!({"tab": "Home"}));
    let _ = h.state_mut().run("select.text", serde_json::json!({"text": "print shop"}));
    steps(&mut h);
    let bold = |h: &H| h.query_all(By::new().role(Role::Button).label("Bold")).next().and_then(|n| n.accesskit_node().toggled());
    let before = bold(&h);
    click(&mut h, "Font Color options");
    assert!(rows(&h, "More Colors") > 0, "the colour picker opens");
    save(&mut h, &dir, "2a-colour-picker");
    click(&mut h, "Bold");
    save(&mut h, &dir, "2b-after-click-on-bold");
    assert_eq!(rows(&h, "More Colors"), 0, "the click closes the picker");
    assert_eq!(bold(&h), before, "and does nothing else");

    click_at(&mut h, egui::pos2(800.0, 500.0), egui::PointerButton::Secondary);
    save(&mut h, &dir, "3a-first-right-click");
    assert_eq!(rows(&h, "Paragraph"), 1, "the menu opens");
    click_at(&mut h, egui::pos2(1200.0, 700.0), egui::PointerButton::Secondary);
    save(&mut h, &dir, "3b-second-right-click");
    assert_eq!(rows(&h, "Paragraph"), 1, "one menu");

    // The Symbol dropdown and the Styles gallery's More list, to set beside Word's.
    h.key_press(egui::Key::Escape);
    steps(&mut h);
    click(&mut h, "More");
    save(&mut h, &dir, "5-styles-more");
    h.key_press(egui::Key::Escape);
    steps(&mut h);
    let _ = h.state_mut().run("ui.tab", serde_json::json!({"tab": "Insert"}));
    steps(&mut h);
    click(&mut h, "Symbol");
    save(&mut h, &dir, "6-symbol-menu");

    // The Home menus set beside Word's: Borders, Multilevel List, Bullets and Numbering.
    h.key_press(egui::Key::Escape);
    steps(&mut h);
    let _ = h.state_mut().run("ui.tab", serde_json::json!({"tab": "Home"}));
    steps(&mut h);
    for (button, name) in [
        ("Borders options", "7-borders-menu"),
        ("Multilevel List options", "8-multilevel-menu"),
        ("Bullets options", "9-bullets-menu"),
        ("Numbering options", "10-numbering-menu"),
    ] {
        click(&mut h, button);
        save(&mut h, &dir, name);
        h.key_press(egui::Key::Escape);
        steps(&mut h);
    }
}

/// The assistants panel beside the document: each assistant, in Arabic and English, light and dark. The page itself is
/// the provider's own and cannot be drawn headless, so the picture shows our bar, the panel's frame and its notice.
#[test]
#[ignore = "writes pictures for review"]
#[cfg(not(target_arch = "wasm32"))]
fn ai_panel_screens() {
    let dir = std::path::PathBuf::from(std::env::var_os("WARAQ_SCREENS_DIR").expect("WARAQ_SCREENS_DIR"));
    std::fs::create_dir_all(&dir).expect("the folder");
    for provider in crate::ai::providers() {
        for code in ["ar", "en"] {
            for dark in [false, true] {
                let name = format!("ai-{}-{code}-{}", provider.name().to_lowercase(), if dark { "dark" } else { "light" });
                picture_set(code, dark, "Home", None, None, move |app| crate::ai::toggle(app, provider), &name, &dir);
                let name = format!("{name}-api");
                picture_set(code, dark, "Home", None, None, move |app| crate::ai::show_api_mode(app, provider), &name, &dir);
                // The same two at 150%: a 1920 × 1080 screen drawn at 1.5, named with the scale.
                let big = (egui::vec2(1280.0, 720.0), 1.5);
                let at = format!("{}-150", name.trim_end_matches("-api"));
                shoot(code, dark, "Home", None, None, move |app| crate::ai::toggle(app, provider), big, &at, &dir);
                shoot(code, dark, "Home", None, None, move |app| crate::ai::show_api_mode(app, provider), big, &format!("{at}-api"), &dir);
            }
        }
    }
}

/// The «AI» menu open at the end of the tab row, in a narrow window and a wide one, at 100% and at 150%.
#[test]
#[ignore = "writes pictures for review"]
#[cfg(not(target_arch = "wasm32"))]
fn ai_menu_screens() {
    use egui_kittest::kittest::Queryable;
    let dir = std::path::PathBuf::from(std::env::var_os("WARAQ_SCREENS_DIR").expect("WARAQ_SCREENS_DIR"));
    std::fs::create_dir_all(&dir).expect("the folder");
    for (code, button) in [("ar", "الذكاء"), ("en", "AI")] {
        for dark in [false, true] {
            for (at, size, scale) in [
                ("narrow", egui::vec2(683.0, 720.0), 1.0_f32),
                ("narrow-150", egui::vec2(683.0, 520.0), 1.5),
                ("wide", egui::vec2(1920.0, 1080.0), 1.0),
                ("wide-150", egui::vec2(1280.0, 720.0), 1.5),
            ] {
                let name = format!("ai-menu-{code}-{}-{at}", if dark { "dark" } else { "light" });
                if !wanted(&name) {
                    continue;
                }
                let lang = Lang::from_code(code).unwrap_or_else(|| panic!("no {code} catalog: set WARAQ_I18N_DIR"));
                crate::i18n::apply_language(lang);
                let session = writewaraq_engine::Session::new(writewaraq_engine::sample::sample_document());
                let host = waraq::host::Host::builder(crate::app_for(&lang)).i18n(crate::i18n::catalogs()).lang(lang.waraq_lang()).build();
                let mut app = WordApp::new(session, Default::default()).with_host(std::sync::Arc::new(host));
                app.ui.language = code.into();
                app.stub_update_check();
                let _ = app.run("ui.theme", serde_json::json!({"value": if dark { "dark" } else { "light" }}));
                let mut h = crate::test_harness::builder_with_fonts(move || crate::ui_fonts(lang))
                    .with_size(size)
                    .with_pixels_per_point(scale)
                    .allow_missing_glyphs()
                    .with_accessibility_check(false)
                    .build_eframe(|_| app);
                for _ in 0..30 {
                    h.step();
                    std::thread::sleep(std::time::Duration::from_millis(80));
                }
                // The topmost of that name: a compact group on Home carries it too.
                h.query_all_by_role_and_label(egui::accesskit::Role::Button, button)
                    .min_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y))
                    .expect("the AI button on the tab row")
                    .click();
                for _ in 0..10 {
                    h.step();
                    std::thread::sleep(std::time::Duration::from_millis(60));
                }
                let image = h.render().expect("the window renders");
                image.save(dir.join(format!("{name}.png"))).expect("the picture is saved");
            }
        }
    }
}

/// The web-mode edit flow: «إرسال المحدد» (instruction and selection on the clipboard), then the bar that appears when
/// a reply is copied, then the one-click replace with its Undo. The page itself is not drawn in pictures.
#[test]
#[ignore = "writes pictures for review"]
#[cfg(all(not(target_arch = "wasm32"), windows))]
fn ai_flow_screens() {
    use egui_kittest::kittest::Queryable;
    type H = egui_kittest::Harness<'static, WordApp>;
    fn steps(h: &mut H, n: usize) {
        for _ in 0..n {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(60));
        }
    }
    let dir = std::path::PathBuf::from(std::env::var_os("WARAQ_SCREENS_DIR").expect("WARAQ_SCREENS_DIR"));
    std::fs::create_dir_all(&dir).expect("the folder");
    for code in ["ar", "en"] {
        for (dark, big) in [(false, false), (true, false), (false, true), (true, true)] {
            let theme = if dark { "dark" } else { "light" };
            let name = format!("ai-flow-{code}-{theme}{}", if big { "-150" } else { "" });
            if !wanted(&name) {
                continue;
            }
            let lang = Lang::from_code(code).unwrap_or_else(|| panic!("no {code} catalog: set WARAQ_I18N_DIR"));
            crate::i18n::apply_language(lang);
            let session = writewaraq_engine::Session::new(writewaraq_engine::sample::sample_document());
            let host = waraq::host::Host::builder(crate::app_for(&lang)).i18n(crate::i18n::catalogs()).lang(lang.waraq_lang()).build();
            let mut app = WordApp::new(session, Default::default()).with_host(std::sync::Arc::new(host));
            app.ui.language = code.into();
            app.stub_update_check();
            let _ = app.run("ui.theme", serde_json::json!({"value": theme}));
            let _ = app.run("select.paragraph", serde_json::json!({}));
            crate::ai::toggle(&mut app, crate::ai::providers()[0]);
            let mut h: H = crate::test_harness::builder_with_fonts(move || crate::ui_fonts(lang))
                .with_size(if big { egui::vec2(1280.0, 720.0) } else { egui::vec2(1440.0, 900.0) })
                .with_pixels_per_point(if big { 1.5 } else { 1.0 })
                .allow_missing_glyphs()
                .with_accessibility_check(false)
                .build_eframe(|_| app);
            steps(&mut h, 20);
            let send = if code == "ar" { "نسخ المحدد للمحادثة" } else { "Copy selection for the chat" };
            h.get_by_label(send).click();
            steps(&mut h, 6);
            image_of(&mut h, &dir, &format!("{name}-1-sent"));
            let reply = if code == "ar" { "يلتقي الجميع كل خميس مساءً في المطبعة القديمة ليصنعوا أشياء جميلة معًا." } else { "Every Thursday evening, everyone meets in the old print shop to make things together." };
            crate::ai::show_copied_reply(h.state_mut(), reply);
            steps(&mut h, 6);
            image_of(&mut h, &dir, &format!("{name}-2-offer"));
            let replace = if code == "ar" { "استبدال المحدد بالرد" } else { "Replace selection with reply" };
            h.get_by_label(replace).click();
            steps(&mut h, 8);
            image_of(&mut h, &dir, &format!("{name}-3-replaced"));
            let undo = if code == "ar" { "تراجع" } else { "Undo" };
            // The title bar has its own Undo; the panel's is below the ribbon.
            h.query_all_by_label(undo).find(|n| n.rect().min.y > 160.0).expect("the panel's Undo").click();
            steps(&mut h, 8);
            image_of(&mut h, &dir, &format!("{name}-4-undone"));
            let longer = if code == "ar" { "يلتقي الجميع كل خميس مساءً.\n\nثم يصنعون أشياء جميلة معًا في المطبعة القديمة.\n\nوالباب مفتوح للجميع." } else { "Every Thursday evening, everyone meets.\n\nThey make things together in the old print shop.\n\nThe door is open to all." };
            crate::ai::show_copied_reply(h.state_mut(), longer);
            steps(&mut h, 6);
            let after = if code == "ar" { "إدراج بعد المحدد" } else { "Insert after selection" };
            h.get_by_label(after).click();
            steps(&mut h, 8);
            image_of(&mut h, &dir, &format!("{name}-5-inserted"));
            crate::ai::toggle(h.state_mut(), crate::ai::providers()[0]);
            steps(&mut h, 8);
            image_of(&mut h, &dir, &format!("{name}-6-closed"));
        }
    }
    fn image_of(h: &mut H, dir: &std::path::Path, name: &str) {
        let image = h.render().expect("the window renders");
        image.save(dir.join(format!("{name}.png"))).expect("the picture is saved");
    }
}

/// The panel after an answer: the three reply buttons, then the insert with its notice and Undo. The provider is a
/// mock that answers at once; nothing leaves the machine.
#[test]
#[ignore = "writes pictures for review"]
#[cfg(not(target_arch = "wasm32"))]
fn ai_reply_screens() {
    use egui_kittest::kittest::Queryable;
    type H = egui_kittest::Harness<'static, WordApp>;
    fn steps(h: &mut H, n: usize) {
        for _ in 0..n {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
    let dir = std::path::PathBuf::from(std::env::var_os("WARAQ_SCREENS_DIR").expect("WARAQ_SCREENS_DIR"));
    std::fs::create_dir_all(&dir).expect("the folder");
    for code in ["ar", "en"] {
        for dark in [false, true] {
            let theme = if dark { "dark" } else { "light" };
            let name = format!("ai-reply-{code}-{theme}");
            if !wanted(&name) {
                continue;
            }
            let lang = Lang::from_code(code).unwrap_or_else(|| panic!("no {code} catalog: set WARAQ_I18N_DIR"));
            crate::i18n::apply_language(lang);
            let session = writewaraq_engine::Session::new(writewaraq_engine::sample::sample_document());
            let host = waraq::host::Host::builder(crate::app_for(&lang)).i18n(crate::i18n::catalogs()).lang(lang.waraq_lang()).build();
            let mut app = WordApp::new(session, Default::default()).with_host(std::sync::Arc::new(host));
            app.ui.language = code.into();
            app.stub_update_check();
            let _ = app.run("ui.theme", serde_json::json!({"value": theme}));
            crate::ai::show_mock_chat(&mut app, if code == "ar" { "هذه صياغة أوضح للفقرة: يلتقي الجميع كل خميس في المطبعة القديمة ليصنعوا أشياء جميلة معًا." } else { "Here is a tighter version: every Thursday evening, everyone meets in the old print shop to make things together." });
            let mut h: H = crate::test_harness::builder_with_fonts(move || crate::ui_fonts(lang))
                .with_size(egui::vec2(1440.0, 900.0))
                .allow_missing_glyphs()
                .with_accessibility_check(false)
                .build_eframe(|_| app);
            steps(&mut h, 40);
            h.get_by_role(egui::accesskit::Role::MultilineTextInput).click();
            steps(&mut h, 3);
            h.get_by_role(egui::accesskit::Role::MultilineTextInput).type_text("Rewrite the first paragraph");
            steps(&mut h, 3);
            h.key_press(egui::Key::Enter);
            steps(&mut h, 30);
            image_of(&mut h, &dir, &name);
            let insert = if code == "ar" { "إدراج في المستند" } else { "Insert into document" };
            h.get_by_label(insert).click();
            steps(&mut h, 10);
            image_of(&mut h, &dir, &format!("{name}-inserted"));
        }
    }
    fn image_of(h: &mut H, dir: &std::path::Path, name: &str) {
        let image = h.render().expect("the window renders");
        image.save(dir.join(format!("{name}.png"))).expect("the picture is saved");
    }
}
