//! Hybrid packet H1-01: shared parity fixtures (see tests/fixtures/parity/).
//! The same fixture files are asserted by the TS suite
//! (koorpu/packages/core/tests/parity_fixtures.test.ts) and the Python suite
//! (tests/test_parity_fixtures.py).

use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn read_json(rel: &str) -> serde_json::Value {
    let path = repo_root().join(rel);
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|e| panic!("invalid JSON in {}: {e}", path.display()))
}

/// Minimal RFC-4180 parser for the fixture: quoted fields, doubled quotes,
/// embedded commas and newlines.
fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut chars = text.chars().peekable();
    let mut in_quotes = false;
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(c);
            }
        } else {
            match c {
                '"' if field.is_empty() => in_quotes = true,
                ',' => {
                    row.push(std::mem::take(&mut field));
                }
                '\n' => {
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                }
                '\r' => {}
                _ => field.push(c),
            }
        }
    }
    if in_quotes {
        panic!("unterminated quoted field in tracker fixture");
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

#[test]
fn dedupe_key_cases_match_ts() {
    let cases = read_json("tests/fixtures/parity/dedupe_cases.json");
    for case in cases["key_cases"].as_array().expect("key_cases array") {
        let get = |k: &str| case[k].as_str().unwrap_or("");
        let got = koorpu_core::compute_dedupe_key(
            get("company"),
            get("title"),
            Some(get("location")),
            get("url"),
        );
        assert_eq!(got, get("expected"), "case {}", get("name"));
    }
}

#[test]
fn scoring_weights_match_framework_and_fixture() {
    let model = koorpu_core::ScoringModel::from_file(
        &repo_root().join("framework/scoring.json"),
    )
    .expect("framework/scoring.json loads");
    let fixture = read_json("tests/fixtures/parity/scoring_weights.json");
    for (stage, weights) in fixture["stageWeights"].as_object().expect("stageWeights object") {
        let got = model
            .stage_weights
            .get(stage)
            .unwrap_or_else(|| panic!("stage {stage} missing from ScoringModel"));
        let num = |k: &str| weights[k].as_f64().expect("weight number");
        assert_eq!(got.technical, num("technical"), "{stage}.technical");
        assert_eq!(got.experience, num("experience"), "{stage}.experience");
        assert_eq!(got.behavioral, num("behavioral"), "{stage}.behavioral");
        assert_eq!(got.career, num("career"), "{stage}.career");
    }
    let bands = fixture["bands"].as_array().expect("bands array");
    assert_eq!(model.bands.len(), bands.len());
    for (got, want) in model.bands.iter().zip(bands) {
        assert_eq!(got.name, want["name"].as_str().expect("band name"));
        assert_eq!(got.min, want["min"].as_f64().expect("band min"));
    }
}

#[test]
fn collapse_cases_match_ts() {
    // H3 dedupe unit: collapse_cases were recorded from TS in H1-01 and
    // asserted only there until this port existed.
    let cases = read_json("tests/fixtures/parity/dedupe_cases.json");
    for case in cases["collapse_cases"].as_array().expect("collapse_cases array") {
        let rows: Vec<koorpu_core::CollapseRow> = case["rows"]
            .as_array()
            .expect("rows array")
            .iter()
            .map(|r| koorpu_core::CollapseRow {
                company: r["company"].as_str().unwrap_or("").to_string(),
                title: r["title"].as_str().unwrap_or("").to_string(),
                location: r["location"].as_str().map(|s| s.to_string()),
                url: r["url"].as_str().unwrap_or("").to_string(),
            })
            .collect();
        let (out, collapsed) = koorpu_core::collapse_req_spread(rows);
        assert_eq!(
            collapsed,
            case["expected_collapsed"].as_u64().expect("expected_collapsed") as usize,
            "case {}",
            case["name"].as_str().unwrap_or("?")
        );
        let locations: Vec<String> = out
            .iter()
            .map(|r| r.location.clone().unwrap_or_default())
            .collect();
        let expected: Vec<String> = case["expected_locations"]
            .as_array()
            .expect("expected_locations array")
            .iter()
            .map(|v| v.as_str().unwrap_or("").to_string())
            .collect();
        assert_eq!(locations, expected, "case {}", case["name"].as_str().unwrap_or("?"));
    }
}

#[test]
fn gate_cases_match_ts() {
    // H3 gate-parity: same cases as koorpu/packages/matching/tests/parity_gates.test.ts.
    let fixture = read_json("tests/fixtures/parity/gate_cases.json");
    let verdict_name = |v: koorpu_core::GateVerdict| match v {
        koorpu_core::GateVerdict::PASS => "PASS",
        koorpu_core::GateVerdict::FAIL => "FAIL",
        koorpu_core::GateVerdict::FLAG => "FLAG",
    };
    for case in fixture["cases"].as_array().expect("cases array") {
        let name = case["name"].as_str().unwrap_or("?");
        let cand_json = &case["candidate"];
        let cand = koorpu_core::Candidate {
            stage: cand_json["stage"].as_str().unwrap_or("").to_string(),
            skills: vec![],
            locations: cand_json["locations"]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str()).map(str::to_string).collect())
                .unwrap_or_default(),
            grad_year: cand_json["gradYear"].as_u64().map(|n| n as u32),
            stipend_floor: cand_json["stipendFloor"].as_f64(),
            ctc_floor: cand_json["ctcFloor"].as_f64(),
            notice_period_days: cand_json["noticePeriodDays"].as_u64().map(|n| n as u32),
            timezone: cand_json["timezone"].as_str().map(str::to_string),
            ..Default::default()
        };
        let description = case["description"].as_str().unwrap_or("");
        let location = case["location"].as_str();
        let result = match case["gate"].as_str().unwrap_or("") {
            "location" => koorpu_core::location_gate(location, &cand),
            "language" => koorpu_core::language_gate(description),
            "eligibility" => koorpu_core::eligibility_gate(description),
            "batch" => koorpu_core::batch_gate(description, &cand),
            "stipend" => koorpu_core::stipend_gate(description, &cand),
            "compensation" => koorpu_core::compensation_gate(description, &cand),
            "bond" => koorpu_core::bond_gate(description),
            other => panic!("unknown gate {other} in case {name}"),
        };
        assert_eq!(
            verdict_name(result.verdict),
            case["expected_verdict"].as_str().expect("expected_verdict"),
            "case {name}"
        );
        if let Some(needle) = case["expected_note_contains"].as_str() {
            assert!(result.note.contains(needle), "case {name}: note {:?} lacks {needle:?}", result.note);
        }
    }
}

#[test]
fn collapse_plan_matches_collapse_req_spread() {
    // Production scrape calls collapse_plan by index; it must apply the same
    // kept-row locations and collapsed count as collapse_req_spread.
    let cases = read_json("tests/fixtures/parity/dedupe_cases.json");
    for case in cases["collapse_cases"].as_array().expect("collapse_cases array") {
        let rows: Vec<koorpu_core::CollapseRow> = case["rows"]
            .as_array()
            .expect("rows array")
            .iter()
            .map(|r| koorpu_core::CollapseRow {
                company: r["company"].as_str().unwrap_or("").to_string(),
                title: r["title"].as_str().unwrap_or("").to_string(),
                location: r["location"].as_str().map(|s| s.to_string()),
                url: r["url"].as_str().unwrap_or("").to_string(),
            })
            .collect();
        let (spread, collapsed) = koorpu_core::collapse_req_spread(rows.clone());
        let plan = koorpu_core::collapse_plan(&rows);
        let planned_locations: Vec<Option<String>> = plan
            .iter()
            .map(|e| e.location.clone())
            .collect();
        let spread_locations: Vec<Option<String>> =
            spread.iter().map(|r| r.location.clone()).collect();
        assert_eq!(planned_locations, spread_locations, "case {}", case["name"].as_str().unwrap_or("?"));
        assert_eq!(
            plan.iter().map(|e| e.collapsed).sum::<usize>(),
            collapsed,
            "case {}",
            case["name"].as_str().unwrap_or("?")
        );
    }

    let singleton = vec![koorpu_core::CollapseRow {
        company: "Example".to_string(),
        title: "SDE Intern".to_string(),
        location: Some("  Bengaluru  ".to_string()),
        url: "https://example.com/jobs/singleton".to_string(),
    }];
    let plan = koorpu_core::collapse_plan(&singleton);
    assert_eq!(plan.len(), 1);
    assert_eq!(plan[0].location.as_deref(), Some("  Bengaluru  "));
}

#[test]
fn embedded_scoring_loads_from_empty_cwd() {
    // H1-02: with no framework/ anywhere above the cwd, the embedded copy
    // loads and matches the on-disk canonical file exactly.
    let empty = std::env::temp_dir().join(format!("applyos-parity-empty-{}", std::process::id()));
    std::fs::create_dir_all(&empty).expect("temp cwd");
    let embedded = koorpu_core::ScoringModel::load_from_cwd(&empty)
        .expect("embedded scoring model loads");
    let _ = std::fs::remove_dir_all(&empty);
    let on_disk = koorpu_core::ScoringModel::from_file(
        &repo_root().join("framework/scoring.json"),
    )
    .expect("framework scoring loads");
    for stage in ["student", "fresher", "experienced", "remote-global"] {
        let a = embedded.stage_weights.get(stage).expect("stage present");
        let b = on_disk.stage_weights.get(stage).expect("stage present");
        assert_eq!((a.technical, a.experience, a.behavioral, a.career),
                   (b.technical, b.experience, b.behavioral, b.career), "{stage}");
    }
    assert_eq!(embedded.bands.len(), on_disk.bands.len());
}

#[test]
fn score_cases_match_ts() {
    // H3 score-parity: same cases as koorpu/packages/matching/tests/parity_score.test.ts.
    // Expected scores recorded from TS scorePosting (canonical, ADR-0011).
    let fixture = read_json("tests/fixtures/parity/score_cases.json");
    let model = koorpu_core::ScoringModel::from_file(
        &repo_root().join("framework/scoring.json"),
    )
    .expect("framework/scoring.json loads");
    for case in fixture["cases"].as_array().expect("cases array") {
        let name = case["name"].as_str().unwrap_or("?");
        let cand_json = &case["candidate"];
        let cand = koorpu_core::Candidate {
            stage: cand_json["stage"].as_str().unwrap_or("").to_string(),
            skills: cand_json["skills"]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str()).map(str::to_string).collect())
                .unwrap_or_default(),
            locations: cand_json["locations"]
                .as_array()
                .map(|a| a.iter().filter_map(|v| v.as_str()).map(str::to_string).collect())
                .unwrap_or_default(),
            grad_year: cand_json["gradYear"].as_u64().map(|n| n as u32),
            ..Default::default()
        };
        let r = koorpu_core::evaluate_posting(
            case["title"].as_str().unwrap_or(""),
            case["description"].as_str().unwrap_or(""),
            case["location"].as_str(),
            &cand,
            &model,
        );
        assert_eq!(
            r.score,
            case["expected_score"].as_f64().expect("expected_score"),
            "case {name}"
        );
        assert_eq!(
            koorpu_core::explained_score(&r.explanation),
            r.score,
            "case {name}: explanation must sum to score"
        );
    }
}

#[test]
fn tracker_fixture_parses_quoted_comma_and_multiline() {
    let raw = std::fs::read_to_string(repo_root().join("tests/fixtures/parity/tracker_rows.csv"))
        .expect("tracker fixture readable");
    let rows = parse_csv(&raw);
    assert_eq!(rows.len(), 4, "header + 3 data rows");
    assert_eq!(rows[1][1], "Acme, Inc.");
    let notes = &rows[2][9];
    assert!(notes.contains("follow-up"), "notes: {notes}");
    assert!(notes.contains('\n'), "notes should keep the embedded newline");
}

#[test]
fn remoteok_pointer_counts_match() {
    let pointer = read_json("tests/fixtures/parity/remoteok_payload.json");
    let feed_path = pointer["feed_fixture"].as_str().expect("feed_fixture");
    let expected_path = pointer["expected_fixture"].as_str().expect("expected_fixture");
    let feed = read_json(feed_path);
    let expected = read_json(expected_path);
    assert_eq!(
        feed.as_array().expect("feed array").len(),
        pointer["feed_entries"].as_u64().expect("feed_entries") as usize
    );
    assert_eq!(
        expected.as_array().expect("expected array").len(),
        pointer["expected_entries"].as_u64().expect("expected_entries") as usize
    );
}

// ADR-0016 Packet 1 (store/state+tracker): TS is the oracle
// (tracker.ts normalizeStatus, state.ts migrate). Recorded 2026-12-26.

#[test]
fn tracker_status_cases_match_ts() {
    let fx = read_json("tests/fixtures/parity/tracker_status_cases.json");
    assert_eq!(koorpu_core::TRACKER_COLUMNS.len(), 14);
    for case in fx["cases"].as_array().expect("cases array") {
        let input = case["input"].as_str().expect("input");
        assert_eq!(
            koorpu_core::normalize_tracker_status(input),
            case["expected"].as_str().expect("expected"),
            "input {input:?}"
        );
    }
}

#[test]
fn seen_store_cases_match_ts() {
    let fx = read_json("tests/fixtures/parity/seen_store_cases.json");
    for case in fx["cases"].as_array().expect("cases array") {
        let name = case["name"].as_str().expect("name");
        let store = koorpu_core::ApplyosStore::open_in_memory().unwrap();
        let dir = std::env::temp_dir().join(format!("applyos-packet1-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("seen_jobs.json");
        std::fs::write(&path, serde_json::to_string(&case["store"]).unwrap()).unwrap();
        let result = store.import_seen_json(&path);
        if let Some(want) = case["expected_error_contains"].as_str() {
            let err = result.expect_err("case must be refused");
            assert!(format!("{err}").contains(want), "case {name}: {err}");
        } else {
            assert_eq!(
                result.unwrap(),
                case["expected_imported"].as_u64().expect("expected_imported") as usize,
                "case {name}"
            );
            let postings = store.list_postings(10).unwrap();
            assert_eq!(postings.len(), 1, "case {name}");
            assert_eq!(
                postings[0].location.as_deref(),
                case["expected_location"].as_str(),
                "case {name}"
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn tracker_header_must_be_canonical_columns_in_order() {
    let store = koorpu_core::ApplyosStore::open_in_memory().unwrap();
    let dir = std::env::temp_dir().join(format!("applyos-packet1-header-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let bad = dir.join("bad.csv");
    std::fs::write(&bad, "role,company,status\nBackend,Acme,applied\n").unwrap();
    let err = store.import_tracker_csv(&bad).expect_err("non-canonical header must be refused");
    assert!(format!("{err}").contains("14 canonical columns"), "{err}");

    let good = dir.join("good.csv");
    std::fs::write(
        &good,
        "date,company,sector,role,role_type,channel,status,contact_person,fit_rating,notes,cv_file,cover_letter_file,source,deadline\n\
         2026-12-01,Acme,SaaS,Backend,internship,portal,no response,Alice,4,note,cv.pdf,,remoteok,2026-12-20\n",
    )
    .unwrap();
    assert_eq!(store.import_tracker_csv(&good).unwrap(), 1);
    let rows = store.list_tracker(Some("no_response")).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].status, "no_response");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn koorpu_eval_corpus_files_parse_cleanly() {
    let corpus_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..")
        .join("koorpu")
        .join("evals")
        .join("corpus");
    let manifest_raw = std::fs::read_to_string(corpus_dir.join("MANIFEST.json"))
        .expect("koorpu/evals/corpus/MANIFEST.json must exist");
    let manifest: serde_json::Value =
        serde_json::from_str(&manifest_raw).expect("MANIFEST.json must be valid JSON");
    assert!(manifest.is_object(), "manifest must be a JSON object");
    for name in ["dedupe.json", "documents.json", "gates.json", "ranking.json"] {
        let raw = std::fs::read_to_string(corpus_dir.join(name))
            .unwrap_or_else(|e| panic!("missing corpus file {name}: {e}"));
        let parsed: serde_json::Value =
            serde_json::from_str(&raw).unwrap_or_else(|e| panic!("invalid JSON in {name}: {e}"));
        assert!(!parsed.is_null(), "corpus file {name} must not be null");
    }
}
