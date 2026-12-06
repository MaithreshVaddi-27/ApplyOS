//! Unified ATS & job-board provider trait + external `--format json` portal plugin bridge.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;
use tokio::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderRow {
    pub id: String,
    pub title: String,
    pub company: String,
    /// Honest `None` when the board omits a location (never `"Unknown"`).
    pub location: Option<String>,
    /// ISO `YYYY-MM-DD`, or `None`.
    pub date: Option<String>,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PluginEnvelope {
    pub results: Vec<ProviderRow>,
}

/// Invoke any `.agents/skills/<portal>-search/cli/src/cli.ts --format json` plugin
/// or compatible script without breaking existing portal ecosystems during migration.
pub async fn run_external_portal_plugin(
    cli_path: &Path,
    query: &str,
    limit: usize,
) -> Result<Vec<ProviderRow>> {
    let out = Command::new("bun")
        .arg("run")
        .arg(cli_path)
        .arg("search")
        .arg("--query")
        .arg(query)
        .arg("--limit")
        .arg(limit.to_string())
        .arg("--format")
        .arg("json")
        .output()
        .await?;

    if !out.status.success() {
        anyhow::bail!(
            "portal plugin {} failed: {}",
            cli_path.display(),
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let parsed: PluginEnvelope = serde_json::from_slice(&out.stdout)?;
    Ok(parsed.results)
}
