//! The About window's credits: every contributor (GitHub login always; display and real names only
//! with recorded consent) and the AI models that helped. The tables are baked into the binary by
//! build.rs from contributors/contributors.json; nothing is
//! read at run time.

use std::borrow::Cow;

use waraq::ui::patterns::form_dialogs::{
    AboutInfo, AboutLayout, AboutLink, AboutTab, Contributor as ContributorCredit, Credits, HostedAbout, ModelCredit,
};

use crate::language_packs::language_data_tab;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contributor {
    pub login: &'static str,
    pub display_name: Option<&'static str>,
    pub real_name: Option<&'static str>,
    pub prs: u64,
    pub commits: u64,
    pub lines_added: u64,
    pub lines_deleted: u64,
    pub binary_added: u64,
    pub binary_deleted: u64,
    /// ISO 8601 UTC; empty for someone credited only through a merged PR.
    pub first_commit: &'static str,
    pub last_commit: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Model {
    pub company: &'static str,
    pub model: &'static str,
    pub version: &'static str,
    pub commits: u64,
    pub lines_added: u64,
    pub lines_deleted: u64,
}

include!(concat!(env!("OUT_DIR"), "/credits.rs"));

/// The baked contributor and model tables as the About dialog's credits. A name is only present where
/// build.rs recorded consent for it; the profile link is the contributor's GitHub page.
pub fn credits() -> Credits {
    let contributors: Vec<ContributorCredit> = CONTRIBUTORS
        .iter()
        .map(|c| {
            let mut credit = ContributorCredit::new(c.login)
                .profile(Cow::Owned(format!("https://github.com/{}", c.login)))
                .counts(c.prs, c.commits)
                .lines(c.lines_added, c.lines_deleted)
                .binary(c.binary_added, c.binary_deleted)
                .active(c.first_commit, c.last_commit);
            if let Some(name) = c.display_name {
                credit = credit.display_name(name);
            }
            if let Some(name) = c.real_name {
                credit = credit.real_name(name);
            }
            credit
        })
        .collect();
    let models: Vec<ModelCredit> =
        MODELS.iter().map(|m| ModelCredit::new(m.company, m.model, m.version).work(m.commits, m.lines_added, m.lines_deleted)).collect();
    Credits::new(contributors, models, TOTAL_COMMITS)
}

/// The About tab's contents: name, blurb, version and build, and the project links in the old About's order (site,
/// source), one to a line. A Nightly window names its channel, its exact feed version
/// and commit, and offers a link to report a problem.
pub fn about_info() -> AboutInfo {
    about_info_for(crate::os_window::identity(), option_env!("WRITEWARAQ_BUILD_SHA"))
}

/// The number of a trial copy, shown after the version in About so that a screenshot says which copy it is. Each
/// copy handed out takes a new one. `None` on every branch that is published.
const TRIAL_COPY: Option<&str> = Some("ai3");

/// The About tab's three lines for `identity`: (name, blurb, version line). A Nightly window's
/// are English only: they are not one of the stable catalogs' strings.
fn about_text(identity: crate::os_window::LaunchIdentity, commit: Option<&str>) -> (String, String, String) {
    match identity {
        crate::os_window::LaunchIdentity::NightlyV1 => {
            let version = option_env!("WRITEWARAQ_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"));
            let commit = commit.filter(|value| !value.is_empty()).unwrap_or("unavailable");
            (
                crate::os_window::name_for(identity).to_string(),
                "A word processor for Arabic and English.\nPart of the Waraq apps.".to_string(),
                format!("{version}\nCommit: {commit}"),
            )
        }
        crate::os_window::LaunchIdentity::Stable => {
            // The dialog's own "Version {version}" words the line, so this is the number and the build only; a build
            // without a baked commit shows the number alone.
            let number = match TRIAL_COPY {
                Some(trial) => format!("{}-{trial}", env!("CARGO_PKG_VERSION")),
                None => env!("CARGO_PKG_VERSION").to_string(),
            };
            let version = match commit.filter(|s| !s.is_empty()) {
                Some(sha) => crate::i18n::fmt(tl!("{version} ({build})"), &[("version", number.as_str()), ("build", sha.get(..8).unwrap_or(sha))]),
                None => number,
            };
            (
                tl!("WriteWaraq").to_string(),
                tl!("A word processor for Arabic and English.\nPart of the Waraq apps.")
                    .to_string(),
                version.to_string(),
            )
        }
    }
}

fn about_info_for(identity: crate::os_window::LaunchIdentity, commit: Option<&str>) -> AboutInfo {
    let (name, blurb, version) = about_text(identity, commit);
    if identity == crate::os_window::LaunchIdentity::NightlyV1 {
        return AboutInfo::new(name, blurb, version)
            .links([
                AboutLink::new("waraqapps.com".to_string(), "https://waraqapps.com"),
                AboutLink::new("Source code: github.com/waraq-apps/writewaraq".to_string(), "https://github.com/waraq-apps/writewaraq"),
                // Opens only after a click; nothing is collected or sent automatically.
                AboutLink::new("Report a problem".to_string(), "https://github.com/waraq-apps/writewaraq/issues"),
            ])
            .built_with("MIT OR Apache-2.0.".to_string());
    }
    AboutInfo::new(name, blurb, version)
        .links([
            AboutLink::new(tl!("waraqapps.com").to_string(), "https://waraqapps.com"),
            AboutLink::new(tl!("Source code: github.com/waraq-apps/writewaraq").to_string(), "https://github.com/waraq-apps/writewaraq"),
            // Open only after a click; nothing is collected or sent automatically.
            AboutLink::new(tl!("Report a problem").to_string(), "https://waraqapps.com/contact?product=write&topic=problem"),
            AboutLink::new(tl!("Send feedback").to_string(), "https://waraqapps.com/contact?product=write"),
        ])
        .built_with(tl!("Copyright © 2026 Waraq Software. MIT OR Apache-2.0.").to_string())
}

/// The About dialog opened on `tab`, with the Language data tab after Models (`AboutTab::App(0)`). The name
/// table of the dialogs opens it for `about`, `contributors`, `models` and `languageData`.
pub(crate) fn about(tab: AboutTab) -> HostedAbout {
    // PLAN: assumed `HostedAbout::layout(self, AboutLayout) -> Self` (look-dialogs-b framework fix)
    HostedAbout::new(about_info(), credits()).app_tab(language_data_tab()).tab(tab).layout(AboutLayout::Listed)
}

/// A Nightly window's About names its channel, keeps the full feed version and commit, invents
/// nothing when the commit is missing, and adds the report link the stable About does not have.
#[cfg(test)]
mod nightly_about_tests {
    use crate::os_window::LaunchIdentity;

    const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    #[test]
    fn nightly_about_names_the_channel_and_keeps_the_full_version_and_commit() {
        let (name, blurb, version) = super::about_text(LaunchIdentity::NightlyV1, Some(COMMIT));
        assert_eq!(name, "WriteWaraq Nightly");
        assert!(blurb.contains("word processor"));
        let package = option_env!("WRITEWARAQ_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"));
        assert_eq!(version, format!("{package}\nCommit: {COMMIT}"));
    }

    #[test]
    fn nightly_about_invents_no_provenance_when_the_commit_is_missing() {
        for commit in [None, Some("")] {
            let (_, _, version) = super::about_text(LaunchIdentity::NightlyV1, commit);
            assert!(version.ends_with("\nCommit: unavailable"), "{version}");
        }
    }

    #[test]
    fn only_the_nightly_about_offers_the_report_link_and_the_stable_name_is_unchanged() {
        let nightly = super::about_info_for(LaunchIdentity::NightlyV1, Some(COMMIT));
        assert!(nightly.links.iter().any(|link| link.url == "https://github.com/waraq-apps/writewaraq/issues"));
        let stable = super::about_info_for(LaunchIdentity::Stable, Some(COMMIT));
        assert!(!stable.links.iter().any(|link| link.url == "https://github.com/waraq-apps/writewaraq/issues"));
        let (name, _, _) = super::about_text(LaunchIdentity::Stable, Some(COMMIT));
        assert_eq!(name, "WriteWaraq");
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use waraq::ui::contract::Role;
    use waraq::ui::dialog::DialogHost;
    use waraq::ui::testing::Fixture;

    use super::*;

    fn column_header(fixture: &Fixture, label: &str) -> egui::Rect {
        fixture
            .by_role(Role::COLUMN_HEADER)
            .into_iter()
            .find(|cell| fixture.tree().name_of(cell.node) == Some(label))
            .unwrap_or_else(|| panic!("missing column header {label:?}"))
            .rect
    }

    fn table_rect(fixture: &Fixture) -> egui::Rect {
        fixture.by_role(Role::TABLE).first().expect("the credits table shows").rect
    }

    /// Verifies that WriteWaraq's `about(AboutTab::Models)` (`AboutLayout::Listed` with the baked
    /// `MODELS` table) fits within the dialog and refits its `Company` column when narrowed.
    /// The original drag-then-content-change refit check (#5588) belongs in `waraq-libs` and is
    /// tracked in `waraq-apps/waraq-libs#3372`.
    #[test]
    fn models_table_refits_to_narrower_window() {
        // A build with no contributors list bakes no models, so the page has no table to refit.
        if MODELS.is_empty() {
            return;
        }
        let wide = egui::vec2(1400.0, 800.0);
        let narrow = egui::vec2(660.0, 800.0);

        let host = Rc::new(RefCell::new(DialogHost::new()));
        let shown_host = Rc::clone(&host);
        let mut fixture = Fixture::new(move |ui| shown_host.borrow_mut().run(ui));
        fixture.room(wide);
        host.borrow_mut().open(about(AboutTab::Models));
        fixture.settle();

        let wide_table = table_rect(&fixture);
        let wide_company = column_header(&fixture, "Company");
        let wide_last = column_header(&fixture, "Lines +/\u{2212}");
        assert!(wide_last.right() <= wide_table.right() + 1.0, "the table opens fitted to the dialog: {wide_last:?} in {wide_table:?}");

        fixture.room(narrow).settle();
        let slim_table = table_rect(&fixture);
        let slim_company = column_header(&fixture, "Company");
        let slim_last = column_header(&fixture, "Lines +/\u{2212}");
        assert!(slim_table.width() < wide_table.width() - 1.0, "hosted About shrinks with window: {slim_table:?} vs {wide_table:?}");
        assert!(slim_company.width() < wide_company.width() - 1.0, "hosted About refits its Company column: {slim_company:?} vs {wide_company:?}");
        assert!(slim_last.right() <= slim_table.right() + 1.0, "the narrower table still fits its last column: {slim_last:?} in {slim_table:?}");
    }
}
