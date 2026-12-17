//! Build settings that nothing else would notice missing.

/// Without it aws-lc may abort the whole process at the first HTTPS
/// connection (SPEC.md §Automatická aktualizace). Cargo passes `[env]` from
/// `.cargo/config.toml` to tests too.
#[test]
fn aws_lc_is_built_without_cpu_jitter_entropy() {
    assert_eq!(
        std::env::var("AWS_LC_SYS_NO_JITTER_ENTROPY").as_deref(),
        Ok("1")
    );
}
