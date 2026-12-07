//! repod config + db file models.

use crate::RepodError;
use std::collections::BTreeMap;

/// One package entry in a repod listing file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbEntry {
    /// Package name.
    pub name: String,
    /// Version (`[epoch:]pkgver-pkgrel`).
    pub version: String,
    /// Architecture (`x86_64`, `any`, ...).
    pub arch: String,
    /// Repository path within the mirror (e.g. `extra/os/x86_64`).
    pub repo_path: String,
    /// Filename on disk.
    pub filename: String,
}

/// repod database: entries keyed by `<repo_path>/<filename>`.
#[derive(Debug, Default)]
pub struct RepodDb {
    /// Entries keyed by repo path then filename.
    pub entries: BTreeMap<String, Vec<DbEntry>>,
}

impl RepodDb {
    /// Total entries across all repos.
    pub fn len(&self) -> usize {
        self.entries.values().map(Vec::len).sum()
    }

    /// Whether the database holds no entries.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// All entries in a given repo path.
    pub fn in_repo(&self, repo_path: &str) -> &[DbEntry] {
        self.entries
            .get(repo_path)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }
}

/// repod.conf-style configuration.
#[derive(Debug, Clone, Default)]
pub struct RepodConfig {
    /// Mirror base URL.
    pub url: String,
    /// Architecture list.
    pub arches: Vec<String>,
    /// Repo list (`extra`, `core`, ...).
    pub repos: Vec<String>,
    /// Whether signatures are required.
    pub require_sig: bool,
}

/// Parse a repod.conf-style file (`key = value`, lists comma-separated).
pub fn parse_config(text: &str) -> Result<RepodConfig, RepodError> {
    let mut cfg = RepodConfig::default();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let (k, v) = (k.trim(), v.trim().trim_matches('"'));
        match k {
            "url" | "URL" => cfg.url = v.to_string(),
            "arches" | "ARCHES" => cfg.arches = split_list(v),
            "repos" | "REPOS" => cfg.repos = split_list(v),
            "require_sig" | "REQUIRE_SIG" => cfg.require_sig = v == "true" || v == "1",
            _ => {}
        }
    }
    Ok(cfg)
}

fn split_list(v: &str) -> Vec<String> {
    v.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

/// Parse a repod db listing file.
///
/// Format: one entry per line, `name version arch repo_path filename`,
/// `#` comments allowed. Blank lines skipped.
pub fn parse_db(text: &str) -> Result<RepodDb, RepodError> {
    let mut db = RepodDb::default();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 5 {
            return Err(RepodError::Parse(format!(
                "line {}: expected 5 fields, got {}",
                n + 1,
                parts.len()
            )));
        }
        let entry = DbEntry {
            name: parts[0].to_string(),
            version: parts[1].to_string(),
            arch: parts[2].to_string(),
            repo_path: parts[3].to_string(),
            filename: parts[4].to_string(),
        };
        db.entries
            .entry(entry.repo_path.clone())
            .or_default()
            .push(entry);
    }
    Ok(db)
}

/// Render a [`RepodDb`] back to listing-file text.
pub fn render_db(db: &RepodDb) -> String {
    let mut out = String::new();
    for (repo, entries) in &db.entries {
        out.push_str(&format!("# {repo}\n"));
        for e in entries {
            out.push_str(&format!(
                "{} {} {} {} {}\n",
                e.name, e.version, e.arch, e.repo_path, e.filename
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_config() {
        let cfg = parse_config(
            "url = https://mirror/\narches = x86_64,any\nrepos = extra,core\nrequire_sig = true\n",
        )
        .unwrap();
        assert_eq!(cfg.url, "https://mirror/");
        assert_eq!(cfg.arches, vec!["x86_64", "any"]);
        assert!(cfg.require_sig);
    }

    #[test]
    fn test_db_roundtrip() {
        let text = "# extra\nfoo 1.0-1 x86_64 extra/os/x86_64 foo-1.0-1-x86_64.pkg.tar.zst\nbar 2.0-1 any extra/os/x86_64 bar-2.0-1-any.pkg.tar.zst\n";
        let db = parse_db(text).unwrap();
        assert_eq!(db.len(), 2);
        let rendered = render_db(&db);
        let db2 = parse_db(&rendered).unwrap();
        assert_eq!(db2.len(), 2);
    }

    #[test]
    fn test_db_rejects_short_lines() {
        assert!(parse_db("foo 1.0 x86_64\n").is_err());
    }
}
