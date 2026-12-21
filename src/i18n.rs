//! Texts for the user (SPEC.md §Překlady). They live in
//! `locales/<language>/app.ftl`, are embedded into the binary and the code
//! refers to them by key. `scripts/check_i18n.py` checks the keys.

use std::sync::LazyLock;
#[cfg(not(test))]
use std::sync::atomic::{AtomicUsize, Ordering};

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};

/// Language code and its texts. The first one is the fallback when the
/// system language is not here (spec ui.md §Jazyky); Czech is the source
/// the others are translated from.
const SOURCES: &[(&str, &str)] = &[
    ("en", include_str!("../locales/en/app.ftl")),
    ("cs", include_str!("../locales/cs/app.ftl")),
    ("de", include_str!("../locales/de/app.ftl")),
    ("fr", include_str!("../locales/fr/app.ftl")),
    ("es", include_str!("../locales/es/app.ftl")),
    ("pl", include_str!("../locales/pl/app.ftl")),
    ("it", include_str!("../locales/it/app.ftl")),
    ("pt", include_str!("../locales/pt/app.ftl")),
];

#[cfg(not(test))]
static CURRENT: AtomicUsize = AtomicUsize::new(0);

#[cfg(not(test))]
fn current_index() -> usize {
    CURRENT.load(Ordering::Relaxed)
}

#[cfg(not(test))]
fn set_current(index: usize) {
    CURRENT.store(index, Ordering::Relaxed);
}

// Unit tests check the Czech source texts and run in parallel: each test
// thread has its own language, Czech unless the test switches it.
#[cfg(test)]
thread_local! {
    static CURRENT: std::cell::Cell<usize> = const { std::cell::Cell::new(1) };
}

#[cfg(test)]
fn current_index() -> usize {
    CURRENT.with(std::cell::Cell::get)
}

#[cfg(test)]
fn set_current(index: usize) {
    CURRENT.with(|c| c.set(index));
}

static BUNDLES: LazyLock<Vec<FluentBundle<FluentResource>>> = LazyLock::new(|| {
    SOURCES
        .iter()
        .map(|(code, source)| bundle(code, source).expect("embedded texts are valid"))
        .collect()
});

fn bundle(code: &str, source: &str) -> Result<FluentBundle<FluentResource>, String> {
    let language = code.parse().map_err(|e| format!("{code}: {e}"))?;
    let resource = FluentResource::try_new(source.to_owned())
        .map_err(|(_, errors)| format!("{code}: {errors:?}"))?;
    let mut bundle = FluentBundle::new_concurrent(vec![language]);
    // No invisible direction marks around values: they break paths and logs.
    bundle.set_use_isolating(false);
    bundle
        .add_resource(resource)
        .map_err(|errors| format!("{code}: {errors:?}"))?;
    Ok(bundle)
}

/// Codes of the supported languages.
pub fn languages() -> impl Iterator<Item = &'static str> + Clone {
    SOURCES.iter().map(|(code, _)| *code)
}

/// Code of the language the texts are shown in now.
pub fn current() -> &'static str {
    SOURCES[current_index()].0
}

/// Name of the language in that language.
pub fn language_name(code: &str) -> String {
    let index = languages().position(|c| c == code).unwrap_or(0);
    format(index, "language-name", &[])
}

/// The user's choice, else the system language, else the fallback.
fn resolve<'a>(
    chosen: Option<&str>,
    system: Option<&str>,
    supported: impl Iterator<Item = &'a str> + Clone,
) -> usize {
    let find = |wanted: &str| {
        let wanted = wanted.split(['-', '_']).next().unwrap_or_default();
        supported.clone().position(|code| code == wanted)
    };
    let found = chosen.and_then(find).or_else(|| system.and_then(find));
    found.unwrap_or(0)
}

/// Switches the language of this process; `None` follows the system.
pub fn apply(chosen: Option<&str>) {
    let system = sys_locale::get_locale();
    let index = resolve(chosen, system.as_deref(), languages());
    set_current(index);
}

/// Text without variables.
pub fn tr(key: &str) -> String {
    format(current_index(), key, &[])
}

/// Text with variables. A number selects the plural form (`{ $count -> … }`).
pub fn tr_args(key: &str, args: &[(&'static str, FluentValue<'_>)]) -> String {
    format(current_index(), key, args)
}

fn format(language: usize, key: &str, args: &[(&'static str, FluentValue<'_>)]) -> String {
    let bundle = &BUNDLES[language];
    let Some(pattern) = bundle.get_message(key).and_then(|m| m.value()) else {
        debug_assert!(false, "missing text {key}");
        return key.to_owned();
    };
    let args: FluentArgs<'_> = args.iter().map(|(k, v)| (*k, v.clone())).collect();
    let mut errors = vec![];
    let text = bundle.format_pattern(pattern, Some(&args), &mut errors);
    debug_assert!(errors.is_empty(), "{key}: {errors:?}");
    text.into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_languages_are_valid() {
        for (code, source) in SOURCES {
            bundle(code, source).unwrap();
            assert!(!language_name(code).is_empty());
        }
    }

    #[test]
    fn choice_then_system_then_fallback() {
        let supported = || ["cs", "en"].into_iter();
        assert_eq!(resolve(Some("en"), Some("cs-CZ"), supported()), 1);
        assert_eq!(resolve(None, Some("en-US"), supported()), 1);
        assert_eq!(resolve(None, Some("en_US.UTF-8"), supported()), 1);
        assert_eq!(resolve(None, Some("de-DE"), supported()), 0);
        // A language the app no longer has.
        assert_eq!(resolve(Some("fr"), Some("en-US"), supported()), 1);
        assert_eq!(resolve(None, None, supported()), 0);
    }

    #[test]
    fn values_are_inserted_without_invisible_marks() {
        let czech = languages().position(|c| c == "cs").unwrap();
        assert_eq!(
            format(czech, "about-version", &[("version", "1.2".into())]),
            "Verze 1.2"
        );
    }

    /// Keys of a Fluent source.
    fn keys(source: &str) -> Vec<&str> {
        source
            .lines()
            .filter_map(|line| line.split_once(" ="))
            .map(|(key, _)| key)
            .filter(|key| {
                key.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
                    && !key.is_empty()
            })
            .collect()
    }

    /// Spec ui.md criterion 15: eight languages, the system language picks
    /// one and every text (window, tray menu, diagnostics) comes from it;
    /// a language the app does not have gives English.
    #[test]
    fn every_language_has_every_text_and_the_system_picks_it() {
        let codes: Vec<_> = languages().collect();
        assert_eq!(codes, ["en", "cs", "de", "fr", "es", "pl", "it", "pt"]);
        let czech = SOURCES.iter().find(|(c, _)| *c == "cs").unwrap().1;
        for (index, (code, source)) in SOURCES.iter().enumerate() {
            let system = format!("{code}-XX");
            assert_eq!(resolve(None, Some(&system), languages()), index);
            assert_eq!(keys(source), keys(czech), "{code}");
            for key in keys(czech) {
                assert!(BUNDLES[index].get_message(key).is_some(), "{code}: {key}");
            }
        }
        assert_eq!(resolve(None, Some("ja-JP"), languages()), 0);
        // „Co je nového“ has every entry in every language too.
        let entries = crate::changelog::entries();
        assert!(!entries.is_empty());
        for (index, code) in codes.iter().enumerate() {
            set_current(index);
            assert_eq!(current(), *code);
            for entry in &entries {
                let crate::changelog::Text::ByLanguage(titles) = &entry.title else {
                    panic!("plain title in a multilingual app");
                };
                assert_eq!(entry.title.get(current()), titles[*code]);
            }
        }
        set_current(1);
        let names: Vec<_> = codes.iter().map(|c| language_name(c)).collect();
        assert_eq!(
            names,
            [
                "English",
                "Čeština",
                "Deutsch",
                "Français",
                "Español",
                "Polski",
                "Italiano",
                "Português"
            ]
        );
    }

    #[test]
    fn czech_plural_forms() {
        let source = "files = { $count ->\n    [one] { $count } soubor\n    [few] { $count } soubory\n   *[other] { $count } souborů\n}\n";
        let bundle = bundle("cs", source).unwrap();
        let text = |count: i32| {
            let args = FluentArgs::from_iter([("count", FluentValue::from(count))]);
            let pattern = bundle.get_message("files").unwrap().value().unwrap();
            bundle
                .format_pattern(pattern, Some(&args), &mut vec![])
                .into_owned()
        };
        assert_eq!(text(1), "1 soubor");
        assert_eq!(text(3), "3 soubory");
        assert_eq!(text(5), "5 souborů");
    }
}
