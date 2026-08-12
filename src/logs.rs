use anyhow::{Context, Result, bail};
use std::process::Command;

/// Fetch the last `lines` log entries from journalctl for danted.
pub fn fetch_logs(lines: usize) -> Result<Vec<String>> {
    let output = Command::new("journalctl")
        .args([
            "-u",
            "danted",
            "--no-pager",
            "-n",
            &lines.to_string(),
            "--output=short-iso",
        ])
        .output()
        .context("failed to run journalctl")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("journalctl failed: {}", stderr.trim());
    }

    let text = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
    Ok(lines)
}
