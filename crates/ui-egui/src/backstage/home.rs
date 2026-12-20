//! File › Home and File › Open: the greeting with templates and recent documents, and the Open
//! page's Browse buttons over the same recent list.

use waraq::ui::buttons::Button;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use waraq::theme::Variant;
use waraq::ui::contract::{Bind, Gap, Props as _, Show as _, ShowCollection as _, ShowContainer as _, clicked};
use waraq::ui::display::{Shade, Text};
use waraq::ui::layout_components::{Row, Stack};
use waraq::theme::TypeRole;
use waraq::ui::primitives::HAlign;
use waraq::ui::runtime::env::Label;
use waraq::ui::tile_grid::TileGrid;
use waraq::ui::tile_grid::Tile;
use waraq::ui::contract::SelectMode;
use waraq::ui::contract::ActivateOn;
use waraq::ui::tile_grid::CaptionPlace;
use waraq::ui::contract::Sizing;
use waraq::ui::list::ThumbAspect;
use waraq::ui::tile_grid::GridZoom;
use waraq::behavior::keyed;
use waraq::ui::text::TextField;
use waraq::ui::shell::{RecentFile, RecentList, StartAction, Template, ThumbKey};
use egui::Ui;
use std::borrow::Cow;
use serde_json::json;

use super::{HOME_TEMPLATES, TEMPLATES, TemplateThumbs, activated, error_line, heading, label, open_recent, subheading, thumbs};
use crate::WordApp;

/// The recent documents as the framework lists them: the app's paths, each named by its file name.
fn recent_files(app: &WordApp) -> Vec<RecentFile> {
    app.ui
        .recent
        .iter()
        .map(|path| {
            let name = std::path::Path::new(path).file_name().map_or_else(|| path.clone(), |n| n.to_string_lossy().into_owned());
            RecentFile::new(path.as_str(), name)
        })
        .collect()
}

/// A template card for each of `list` (display label, `file.new` id), named in the interface language.
pub(super) fn template_cards(list: &[(&str, &str)]) -> Vec<Template> {
    list.iter().map(|(name, id)| Template::new(*id, crate::i18n::tc("template", name).to_string(), "")).collect()
}

/// Runs what the user did on a start screen or recent list. A failed open stays on the page as its
/// error (`BackstageState::open_error`); a later success clears it.
fn run_actions(app: &mut WordApp, actions: Vec<StartAction>) {
    for action in actions {
        match action {
            StartAction::New | StartAction::MoreTemplates => app.ui.backstage_page = "new".into(),
            StartAction::Open => {
                let _ = app.run("ui.openFileDialog", json!({}));
            }
            StartAction::OpenRecent(path) => {
                let failed = open_recent(app, &path.to_string_lossy()).err();
                if failed.is_none() {
                    app.canvas.focus_page_after_pass();
                }
                app.backstage_state.open_error = failed;
            }
            StartAction::RemoveRecent(path) => {
                let _ = app.run("ui.recentRemove", json!({"path": path.to_string_lossy()}));
            }
            StartAction::ClearRecent => {
                let _ = app.run("ui.recentClear", json!({}));
            }
            StartAction::UseTemplate(id) => {
                let _ = app.run("file.new", json!({"template": id, "lang": thumbs::template_lang()}));
                app.ui.backstage = false;
                app.canvas.focus_page_after_pass();
            }
            // Pins, folders and reveal are not part of File.
            _ => {}
        }
    }
}

/// When each listed document was last changed: `None` for a file that is not there. Read on a thread, so a
/// network folder that is slow to answer never stalls the window.
#[derive(Default)]
pub(crate) struct Modified {
    asked: Vec<String>,
    known: Arc<Mutex<HashMap<String, Option<u64>>>>,
}

impl Modified {
    fn ask(&mut self, ctx: &egui::Context, paths: &[String]) {
        let new: Vec<String> = paths.iter().filter(|p| !self.asked.contains(p)).cloned().collect();
        if new.is_empty() || cfg!(target_arch = "wasm32") {
            return;
        }
        self.asked.extend(new.iter().cloned());
        let (known, ctx) = (self.known.clone(), ctx.clone());
        std::thread::spawn(move || {
            for path in new {
                let at = std::fs::metadata(crate::prefs::expand_recent_path(&path))
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs());
                if let Ok(mut known) = known.lock() {
                    known.insert(path, at);
                }
                ctx.request_repaint();
            }
        });
    }

    fn get(&self, path: &str) -> Option<Option<u64>> {
        self.known.lock().ok().and_then(|known| known.get(path).copied())
    }
}

fn age(modified: u64) -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(modified, |d| d.as_secs());
    let days = now.saturating_sub(modified) / 86_400;
    let n = |count: u64| count.to_string();
    match days {
        0 => tl!("Today").to_string(),
        1 => tl!("Yesterday").to_string(),
        2..=30 => crate::i18n::fmt(tl!("{n} days ago"), &[("n", &n(days))]),
        31..=364 => crate::i18n::fmt(tl!("{n} months ago"), &[("n", &n(days / 30))]),
        _ => crate::i18n::fmt(tl!("{n} years ago"), &[("n", &n(days / 365))]),
    }
}

/// Home: Blank and the templates on the plain page, then the recent or pinned documents with a search box.
/// The folder a file sits in, as Word's list shows it: from the user's own folder, levels set apart by ».
fn short_folder(path: &str) -> String {
    let parent = std::path::Path::new(path).parent().unwrap_or_else(|| std::path::Path::new(""));
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" });
    let below = home.as_ref().and_then(|h| parent.strip_prefix(h).ok()).unwrap_or(parent);
    let parts: Vec<String> = below
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(n) => Some(n.to_string_lossy().into_owned()),
            std::path::Component::Prefix(p) => Some(p.as_os_str().to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    parts.join(" » ")
}

pub(super) fn home(ui: &mut Ui, app: &mut WordApp) {
    let ctx = ui.ctx().clone();
    heading(ui, "Home");
    if let Some(error) = app.backstage_state.open_error.clone() {
        error_line(ui, &error);
    }
    subheading(ui, "New");
    let cards = template_cards(&TEMPLATES[..HOME_TEMPLATES.min(TEMPLATES.len())]);
    let store = thumbs::store(&ctx);
    let region = app.session.region();
    let (wide, high) = thumbs::page_aspect(&region);
    let source = TemplateThumbs { region };
    let (store, source) = (&store, &source);
    let items = keyed(&cards, |t: &Template| t.id.clone()).with_text(|t| Cow::Borrowed(t.name.as_str()));
    let grid = TileGrid::<String>::new(label("Templates"))
        .select(SelectMode::Single)
        .activate(ActivateOn::Click)
        .caption(CaptionPlace::Below)
        .card()
        .aspect(f32::from(wide) / f32::from(high))
        .zoom(GridZoom::Fixed(1.35))
        .sizing(Sizing::FillWidth)
        .natural_height(true);
    let out = grid.show_items(ui, &items, &mut |id, _| {
        let Some(card) = cards.iter().find(|c| &c.id == id) else { return Tile::new(Label::Empty) };
        let thumb = ThumbKey::Template(card.id.clone());
        Tile::new(Label::from(card.name.clone()))
            .thumb(ThumbAspect::new(wide, high), move |cx, rect| thumbs::paint(cx, rect, store, source, &thumb))
    });
    for id in activated(out.response.events) {
        run_actions(app, vec![StartAction::UseTemplate(id)]);
    }
    if clicked(&Button::new(label("More templates →")).id_salt("home-more-templates").variant(Variant::GHOST).show(ui)) {
        app.ui.backstage_page = "new".into();
    }
    recent_section(ui, app);
}

/// Recent / Pinned tabs, the search box, and a row per document: name, folder, when it was changed, a pin and ×.
fn recent_section(ui: &mut Ui, app: &mut WordApp) {
    let ctx = ui.ctx().clone();
    let pinned_tab = app.backstage_state.pinned_tab;
    let _ = Row::new().gap(Gap::Tight).show(ui, |ui, _| {
        for (pinned, name) in [(false, "Recent"), (true, "Pinned")] {
            let tab = Button::new(label(name)).id_salt(("home-tab", name)).variant(Variant::GHOST).selected(pinned_tab == pinned);
            if clicked(&tab.show(ui)) {
                app.backstage_state.pinned_tab = pinned;
            }
        }
    });
    let mut query = app.backstage_state.recent_query.clone();
    let _ = TextField::search(label("Search"), Bind::bound(&mut query)).placeholder(label("Search")).show(ui);
    let needle = query.trim().to_lowercase();
    app.backstage_state.recent_query = query;
    let list = if pinned_tab { app.ui.pinned.clone() } else { app.ui.recent.iter().take(app.ui.recent_shown()).cloned().collect() };
    app.backstage_state.modified.ask(&ctx, &list);
    let file_name = |path: &str| std::path::Path::new(path).file_name().map_or_else(|| path.to_string(), |n| n.to_string_lossy().into_owned());
    let shown: Vec<String> = list.into_iter().filter(|p| needle.is_empty() || file_name(p).to_lowercase().contains(&needle)).collect();
    if shown.is_empty() {
        let text = if !needle.is_empty() {
            "No document matches the search."
        } else if pinned_tab {
            "No pinned documents yet."
        } else {
            "Documents you open will show up here."
        };
        let _ = Text::new(label(text)).shade(Shade::Muted).show(ui);
        return;
    }
    for path in shown {
        // Isolated as a left-to-right path in both interfaces, so an Arabic name keeps its extension at the end
        // («تقرير المشروع.docx», not «docx.تقرير المشروع») and the folder levels keep their order: an English row
        // with an Arabic file name would otherwise take the name's direction.
        let name = waraq::i18n::path(&file_name(&path), waraq::i18n::Direction::Rtl);
        let folder = waraq::i18n::path(&short_folder(&path), waraq::i18n::Direction::Rtl);
        let known = app.backstage_state.modified.get(&path);
        let missing = known == Some(None);
        let when = match known {
            Some(Some(at)) => age(at),
            Some(None) => tl!("Not found").to_string(),
            None => String::new(),
        };
        let pinned = app.ui.pinned.contains(&path);
        let _ = Row::new().gap(Gap::Tight).fill_width().show(ui, |ui, _| {
            // As Word lists a file: its name, and the folder on a second line under it.
            let mut open = None;
            let _ = Stack::new().gap(Gap::None).show(ui, |ui, _| {
                let button = Button::new(Label::from(name.clone()))
                    .id_salt(("home-open", path.as_str()))
                    .icon(crate::icons::spec("blankPage"))
                    .variant(Variant::GHOST)
                    .align(HAlign::Start)
                    .enabled(!missing)
                    .tooltip(path.clone())
                    .show(ui);
                open = Some(clicked(&button));
                let _ = Text::new(Label::from(folder.clone())).role(TypeRole::Caption).shade(Shade::Muted).show(ui);
            });
            let _ = Text::new(Label::from(when.clone())).shade(Shade::Muted).show(ui);
            let pin = Button::new(label(if pinned { "Unpin" } else { "Pin" })).id_salt(("home-pin", path.as_str())).variant(Variant::GHOST);
            let toggled = clicked(&pin.show(ui));
            let remove = Button::new(Label::from("×".to_string())).id_salt(("home-remove", path.as_str())).variant(Variant::GHOST);
            let removed = clicked(&remove.tooltip(tl!("Remove from list").to_string()).show(ui));
            if toggled {
                if pinned {
                    app.ui.pinned.retain(|p| p != &path);
                } else {
                    app.ui.pinned.insert(0, path.clone());
                }
                let _ = app.flush_prefs();
            } else if removed {
                if pinned_tab {
                    app.ui.pinned.retain(|p| p != &path);
                    let _ = app.flush_prefs();
                } else {
                    let _ = app.run("ui.recentRemove", json!({"path": path}));
                }
            } else if open == Some(true) {
                run_actions(app, vec![StartAction::OpenRecent(path.clone().into())]);
            }
        });
    }
}

/// Account: who is signed in, the plan and the days left, with sign in and out in the licence window.
pub(super) fn account(ui: &mut Ui, app: &mut WordApp) {
    heading(ui, "Account");
    #[cfg(not(target_arch = "wasm32"))]
    {
        let status = app.licence.as_ref().map(|gate| gate.status().clone());
        match status {
            Some(status) => {
                let days = days_left_text(status.owner, status.days_left, status.end.as_deref());
                for (name, value) in [("Name", status.name.clone()), ("Email", status.email.clone()), ("Plan", status.plan.clone()), ("Days left", days)] {
                    let value = if value.is_empty() { "—".to_string() } else { value };
                    let _ = Row::new().gap(Gap::Item).show(ui, |ui, _| {
                        let _ = Text::new(label(name)).shade(Shade::Muted).show(ui);
                        let _ = Text::new(Label::from(value.clone())).show(ui);
                    });
                }
                // The licence window signs in, and asks before it signs out.
                let sign = if status.email.is_empty() { "Sign in" } else { "Sign out" };
                if clicked(&Button::new(label(sign)).id_salt("account-manage").show(ui)) {
                    app.open_licence_account();
                }
            }
            None => {
                let _ = Text::new(label("This copy has no account.")).shade(Shade::Muted).show(ui);
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    waraq_licence::ui::footer(ui, crate::licence::ui_lang(), env!("CARGO_PKG_VERSION"));
}

/// The days left, with the end date in brackets; the owner plan has no end.
fn days_left_text(owner: bool, days: Option<i64>, end: Option<&str>) -> String {
    if owner {
        return tl!("Unlimited").to_string();
    }
    match (days, end) {
        (Some(days), Some(end)) => format!("{} ({end})", days.max(0)),
        (Some(days), None) => days.max(0).to_string(),
        (None, _) => "—".to_string(),
    }
}

#[cfg(test)]
mod licence_text_tests {
    #[test]
    fn the_owner_plan_shows_unlimited() {
        let unlimited = tl!("Unlimited").to_string();
        assert_eq!(super::days_left_text(true, Some(3), Some("2026-12-31")), unlimited);
        assert_eq!(super::days_left_text(false, Some(3), Some("2026-12-31")), "3 (2026-12-31)");
        assert_eq!(super::days_left_text(false, None, None), "—");
    }
}

/// Open: Browse for a file, then the recent documents.
pub(super) fn open(ui: &mut Ui, app: &mut WordApp) {
    heading(ui, "Open");
    if clicked(&Button::new(label("Browse…")).id_salt("open-browse").show(ui)) {
        let _ = app.run("ui.openFileDialog", json!({}));
    }
    // Linux and the BSDs (#576): the system dialog needs a file chooser portal or zenity; when it
    // doesn't show up, WriteWaraq's own browser is always one click away.
    #[cfg(all(unix, not(target_os = "macos"), not(target_arch = "wasm32")))]
    if clicked(
        &Button::new(label("Browse in WriteWaraq…"))
            .id_salt("open-browse-own")
            .tooltip(tl!("Open a file with WriteWaraq's own browser when the system file dialog doesn't appear.").to_owned())
            .show(ui),
    ) {
        let _ = app.run("ui.fileBrowser", json!({}));
    }
    if let Some(error) = app.backstage_state.open_error.clone() {
        error_line(ui, &error);
    }
    let recent = recent_files(app);
    let out = RecentList::new(&recent).max_recent(app.ui.recent_shown()).empty(label("Documents you open will show up here.")).show(ui);
    run_actions(app, out.actions);
}
