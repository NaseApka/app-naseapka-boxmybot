//! Texts for the user (SPEC.md §Překlady). They live in
//! `locales/<language>/app.ftl`, are embedded into the binary and the code
//! refers to them by key. `scripts/check_i18n.py` checks the keys.

use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};

/// Language code and its texts. The first one is the fallback. The app adds
/// more languages here and in `locales/`.
const SOURCES: &[(&str, &str)] = &[("cs", include_str!("../locales/cs/app.ftl"))];

static CURRENT: AtomicUsize = AtomicUsize::new(0);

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
    CURRENT.store(index, Ordering::Relaxed);
}

/// Text without variables.
pub fn tr(key: &str) -> String {
    format(CURRENT.load(Ordering::Relaxed), key, &[])
}

/// Text with variables. A number selects the plural form (`{ $count -> … }`).
pub fn tr_args(key: &str, args: &[(&'static str, FluentValue<'_>)]) -> String {
    format(CURRENT.load(Ordering::Relaxed), key, args)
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
        assert_eq!(
            tr_args("about-version", &[("version", "1.2".into())]),
            "Verze 1.2"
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
