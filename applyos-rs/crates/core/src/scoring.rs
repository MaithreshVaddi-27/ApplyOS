use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GateVerdict {
    PASS,
    FAIL,
    FLAG,
    NotEvaluated,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateResult {
    pub gate: String,
    pub verdict: GateVerdict,
    pub note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Band {
    StrongFit,
    GoodFit,
    ModerateFit,
    WeakFit,
    PoorFit,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StageWeights {
    pub technical_match: f64,
    pub experience_fit: f64,
    pub domain_fit: f64,
    pub growth_trajectory: f64,
}

/// Canonical scoring tables read directly from `framework/scoring.json` (single source of truth).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoringModel {
    pub scoring_version: String,
    pub stage_weights: HashMap<String, StageWeights>,
}

impl ScoringModel {
    pub fn from_file(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&raw)?)
    }

    pub fn band_for(score: f64) -> Band {
        if score >= 75.0 {
            Band::StrongFit
        } else if score >= 60.0 {
            Band::GoodFit
        } else if score >= 45.0 {
            Band::ModerateFit
        } else if score >= 30.0 {
            Band::WeakFit
        } else {
            Band::PoorFit
        }
    }
}

#[derive(Debug, Clone)]
pub struct Candidate {
    pub stage: String,
    pub skills: Vec<String>,
    pub locations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationResult {
    pub score: f64,
    pub verdict: Band,
    pub gates: Vec<GateResult>,
    pub strengths: Vec<String>,
    pub gaps: Vec<String>,
}

/// Deterministic keyword/location evaluation mirroring `@applyos/matching`.
pub fn evaluate_posting(
    title: &str,
    description: &str,
    location: Option<&str>,
    candidate: &Candidate,
    model: &ScoringModel,
) -> EvaluationResult {
    let text = format!("{title} {description}").to_lowercase();
    let mut hits = Vec::new();
    let mut gaps = Vec::new();
    for skill in &candidate.skills {
        let lower = skill.to_lowercase();
        if text.contains(&lower) {
            hits.push(skill.clone());
        } else {
            gaps.push(skill.clone());
        }
    }

    let tech_raw = if candidate.skills.is_empty() {
        0.5
    } else {
        hits.len() as f64 / candidate.skills.len() as f64
    };

    let loc_gate = match (location, candidate.locations.is_empty()) {
        (None, _) => GateResult {
            gate: "location".into(),
            verdict: GateVerdict::NotEvaluated,
            note: "posting did not state a location".into(),
        },
        (Some(loc), false) => {
            let loc_l = loc.to_lowercase();
            let matched = loc_l.contains("remote")
                || candidate
                    .locations
                    .iter()
                    .any(|want| loc_l.contains(&want.to_lowercase()));
            GateResult {
                gate: "location".into(),
                verdict: if matched { GateVerdict::PASS } else { GateVerdict::FAIL },
                note: format!("posting location: {loc}"),
            }
        }
        (Some(loc), true) => GateResult {
            gate: "location".into(),
            verdict: GateVerdict::PASS,
            note: format!("posting location: {loc}"),
        },
    };

    let weights = model
        .stage_weights
        .get(&candidate.stage)
        .cloned()
        .unwrap_or(StageWeights {
            technical_match: 0.35,
            experience_fit: 0.25,
            domain_fit: 0.15,
            growth_trajectory: 0.25,
        });

    let score = ((weights.technical_match * tech_raw
        + weights.experience_fit * 0.7
        + weights.domain_fit * 0.6
        + weights.growth_trajectory * 0.7)
        * 100.0)
        .clamp(0.0, 100.0);

    EvaluationResult {
        score: score.round(),
        verdict: ScoringModel::band_for(score),
        gates: vec![loc_gate],
        strengths: hits,
        gaps,
    }
}
