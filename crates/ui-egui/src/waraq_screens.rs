//! Two pictures of the whole window, Arabic and English, drawn headless on CI for review.
//! Ignored by default: run with `--ignored` and `WARAQ_SCREENS_DIR` set.

use crate::WordApp;
use crate::i18n::Lang;

fn picture(code: &str, dir: &std::path::Path) {
    let lang = Lang::from_code(code).unwrap_or_else(|| panic!("no {code} catalog: set WARAQ_I18N_DIR"));
    crate::i18n::apply_language(lang);
    let session = writewaraq_engine::Session::new(writewaraq_engine::sample::sample_document());
    let host = waraq::host::Host::builder(crate::APP).i18n(crate::i18n::catalogs()).lang(lang.waraq_lang()).build();
    let mut app = WordApp::new(session, Default::default()).with_host(std::sync::Arc::new(host));
    app.ui.language = code.into();
    app.stub_update_check();
    let mut h = crate::test_harness::builder_with_fonts(move || crate::ui_fonts(lang))
        .with_size(egui::vec2(1440.0, 900.0))
        .build_eframe(|_| app);
    // Fonts install and pages render over the first frames.
    for _ in 0..40 {
        h.step();
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let image = h.render().expect("the window renders");
    image.save(dir.join(format!("interface-{code}.png"))).expect("the picture is saved");
}

#[test]
#[ignore = "writes pictures for review"]
fn interface_screens() {
    let dir = std::path::PathBuf::from(std::env::var_os("WARAQ_SCREENS_DIR").expect("WARAQ_SCREENS_DIR"));
    std::fs::create_dir_all(&dir).expect("the folder");
    picture("ar", &dir);
    picture("en", &dir);
}
