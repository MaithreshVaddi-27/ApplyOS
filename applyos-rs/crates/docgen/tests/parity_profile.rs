//! Hybrid packet H3 profile parity: shared cases in tests/fixtures/parity/profile_cases.json.
//! The TS suite asserts the same needles (applyos/packages/docgen/tests/parity_profile.test.ts).

use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn patched(fixture: &serde_json::Value, patch: &serde_json::Value) -> serde_json::Value {
    let mut merged = fixture["valid"].clone();
    if let (Some(obj), Some(patch)) = (merged.as_object_mut(), patch.as_object()) {
        for (k, v) in patch {
            obj.insert(k.clone(), v.clone());
        }
    }
    merged
}

#[test]
fn profile_cases_match_ts() {
    let raw = std::fs::read_to_string(repo_root().join("tests/fixtures/parity/profile_cases.json"))
        .expect("profile fixture readable");
    let fixture: serde_json::Value = serde_json::from_str(&raw).expect("profile fixture JSON");

    let warnings = applyos_docgen::validate_profile_value(&fixture["valid"])
        .expect("valid profile passes");
    assert!(warnings.is_empty(), "valid profile warnings: {warnings:?}");

    for case in fixture["invalid"].as_array().expect("invalid array") {
        let name = case["name"].as_str().unwrap_or("?");
        let needle = case["needle"].as_str().expect("needle");
        let input = patched(&fixture, &case["patch"]);
        let err = applyos_docgen::validate_profile_value(&input)
            .expect_err(&format!("case {name} must fail"));
        let message = err.to_string();
        assert!(message.starts_with("profile invalid: "), "case {name}: {message}");
        assert!(message.contains(needle), "case {name}: {message} lacks {needle}");
    }

    let warning_input = patched(&fixture, &fixture["warning_patch"]);
    let warnings = applyos_docgen::validate_profile_value(&warning_input)
        .expect("warning case passes");
    assert_eq!(warnings.len(), 1, "warning case: {warnings:?}");
    assert!(
        warnings[0].contains(fixture["warning_needle"].as_str().expect("warning_needle")),
        "warning case: {}",
        warnings[0]
    );
}
