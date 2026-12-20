//! The `lab.yml` data model and its validation rules.
//!
//! The full contract is documented in `docs/lab-format.md`.

use serde::{Deserialize, Serialize};

/// Lab difficulty levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

/// Severity of a single bug.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

impl Difficulty {
    /// Lowercase display form (`easy`, `medium`, `hard`).
    pub fn as_str(self) -> &'static str {
        match self {
            Difficulty::Easy => "easy",
            Difficulty::Medium => "medium",
            Difficulty::Hard => "hard",
        }
    }
}

/// Who a lab comes from: this project (`official`) or a contributor
/// (`community`). Community labs are shown with a trust warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LabSource {
    /// Maintained in this repository by the BountyLab team.
    #[default]
    Official,
    /// Contributed by the community (requires `author`).
    Community,
}

impl LabSource {
    /// Lowercase display form (`official`, `community`).
    pub fn as_str(self) -> &'static str {
        match self {
            LabSource::Official => "official",
            LabSource::Community => "community",
        }
    }
}

/// In-scope and out-of-scope targets shown to the player.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    /// In-scope URLs (must not be empty).
    #[serde(rename = "in")]
    pub in_scope: Vec<String>,
    /// Out-of-scope descriptions (may be empty).
    #[serde(default)]
    pub out: Vec<String>,
}

/// A test account handed out to the player.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Account {
    pub email: String,
    pub password: String,
    pub role: String,
}

/// One intentionally vulnerable bug the player must find.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bug {
    pub id: String,
    pub title: String,
    pub severity: Severity,
    pub cwe: String,
    pub points: u32,
    /// Lowercase or uppercase sha256 hex digest of the flag. Never the
    /// plain flag itself.
    pub flag_hash: String,
}

/// A hint revealed one at a time via `bountylab hint`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hint {
    /// Id of the bug this hint belongs to (must exist in `bugs`).
    pub bug: String,
    pub text: String,
}

/// A complete lab, parsed from `lab.yml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lab {
    /// Unique slug, e.g. `paynest`.
    pub id: String,
    /// Display name, e.g. `PayNest`.
    pub name: String,
    /// Fictional company line, e.g. `PayNest Inc. (fictional)`.
    pub company: String,
    /// Free-form category, e.g. `fintech`.
    pub category: String,
    pub difficulty: Difficulty,
    /// Lab format version (currently `1`).
    pub version: u32,
    /// One-line summary shown in the library.
    pub summary: String,
    pub scope: Scope,
    /// Hostnames managed via the hosts file (bare hostnames, no scheme).
    pub hosts: Vec<String>,
    /// Test accounts (optional but almost always needed).
    #[serde(default)]
    pub accounts: Vec<Account>,
    /// At least one bug.
    pub bugs: Vec<Bug>,
    /// Optional hints, each referencing a bug id.
    #[serde(default)]
    pub hints: Vec<Hint>,
    /// Where the lab comes from (`official` by default).
    #[serde(default)]
    pub source: LabSource,
    /// Author handle for community labs (e.g. a GitHub username).
    #[serde(default)]
    pub author: Option<String>,
}

impl Lab {
    /// `Official` or `Community (@author)` for display.
    pub fn source_label(&self) -> String {
        match self.source {
            LabSource::Official => "Official".to_string(),
            LabSource::Community => match &self.author {
                Some(author) => format!("Community (@{author})"),
                None => "Community".to_string(),
            },
        }
    }

    /// True for community-contributed labs.
    pub fn is_community(&self) -> bool {
        self.source == LabSource::Community
    }

    /// The trust warning shown before starting a community lab.
    pub fn trust_warning(&self) -> Option<String> {
        self.is_community().then(|| {
            format!(
                "⚠️ Community-contributed lab by @{}. Provided 'as-is' without warranty. Always inspect lab files if unsure.",
                self.author.as_deref().unwrap_or("unknown")
            )
        })
    }

    /// Returns every validation problem. An empty vec means the lab is valid.
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();

        if !is_slug(&self.id) {
            problems.push(format!(
                "id: '{0}' is not a valid slug (lowercase letters, digits and dashes, must not start with a dash)",
                self.id
            ));
        }
        for (field, value) in [
            ("name", &self.name),
            ("company", &self.company),
            ("category", &self.category),
            ("summary", &self.summary),
        ] {
            if value.trim().is_empty() {
                problems.push(format!("{field}: must not be empty"));
            }
        }
        if self.version == 0 {
            problems.push("version: must be 1 or higher".to_string());
        }

        // Ids used by BountyLab itself (the proxy and the template).
        const RESERVED_IDS: [&str; 2] = ["proxy", "template"];
        if RESERVED_IDS.contains(&self.id.as_str()) {
            problems.push(format!(
                "id: '{}' is reserved by BountyLab (use another id)",
                self.id
            ));
        }

        if self.source == LabSource::Community {
            match self.author.as_deref().map(str::trim) {
                Some(author) if !author.is_empty() => {
                    let valid = author.len() <= 39
                        && author
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
                    if !valid {
                        problems.push(format!(
                            "author: '{author}' is not a valid handle (letters, digits, '-', '_', max 39)"
                        ));
                    }
                }
                _ => problems.push(
                    "author: required for community labs (e.g. your GitHub username)".to_string(),
                ),
            }
        }

        let in_scope: Vec<&String> = self
            .scope
            .in_scope
            .iter()
            .filter(|s| !s.trim().is_empty())
            .collect();
        if in_scope.is_empty() {
            problems.push("scope.in: must contain at least one target".to_string());
        }

        if self.hosts.is_empty() {
            problems.push("hosts: must contain at least one hostname".to_string());
        }
        for host in &self.hosts {
            let host = host.trim();
            if host.is_empty() {
                problems.push("hosts: must not contain empty entries".to_string());
            } else if host.contains("://") {
                problems.push(format!(
                    "hosts: '{host}' must be a bare hostname without a scheme"
                ));
            }
        }

        if self.bugs.is_empty() {
            problems.push("bugs: must contain at least one bug".to_string());
        }
        let mut seen_bug_ids: Vec<&str> = Vec::new();
        for (i, bug) in self.bugs.iter().enumerate() {
            let at = format!("bugs[{i}]");
            if !is_slug(&bug.id) {
                problems.push(format!(
                    "{at}.id: '{0}' is not a valid slug (lowercase letters, digits and dashes)",
                    bug.id
                ));
            } else if seen_bug_ids.contains(&bug.id.as_str()) {
                problems.push(format!("{at}.id: duplicate bug id '{}'", bug.id));
            } else {
                seen_bug_ids.push(&bug.id);
            }
            if bug.title.trim().is_empty() {
                problems.push(format!("{at}.title: must not be empty"));
            }
            if !is_cwe(&bug.cwe) {
                problems.push(format!(
                    "{at}.cwe: '{}' is not of the form CWE-<number>",
                    bug.cwe
                ));
            }
            if bug.points == 0 {
                problems.push(format!("{at}.points: must be greater than 0"));
            }
            if !is_sha256_hex(&bug.flag_hash) {
                problems.push(format!(
                    "{at}.flag_hash: must be a 64-character sha256 hex digest, never a plain flag"
                ));
            }
        }

        for (i, hint) in self.hints.iter().enumerate() {
            let at = format!("hints[{i}]");
            if hint.text.trim().is_empty() {
                problems.push(format!("{at}.text: must not be empty"));
            }
            if !seen_bug_ids.contains(&hint.bug.as_str()) {
                problems.push(format!(
                    "{at}.bug: '{}' does not match any bug id",
                    hint.bug
                ));
            }
        }

        let mut seen_emails: Vec<&str> = Vec::new();
        for (i, account) in self.accounts.iter().enumerate() {
            let at = format!("accounts[{i}]");
            if account.email.trim().is_empty() {
                problems.push(format!("{at}.email: must not be empty"));
            } else if seen_emails.contains(&account.email.as_str()) {
                problems.push(format!("{at}.email: duplicate account '{}'", account.email));
            } else {
                seen_emails.push(&account.email);
            }
            if account.password.is_empty() {
                problems.push(format!("{at}.password: must not be empty"));
            }
            if account.role.trim().is_empty() {
                problems.push(format!("{at}.role: must not be empty"));
            }
        }

        problems
    }

    /// Total points awarded for finding every bug in this lab.
    pub fn total_points(&self) -> u32 {
        self.bugs.iter().map(|b| b.points).sum()
    }
}

/// Lowercase slug: `a-z`, `0-9`, dashes, must not start or end with a dash.
pub fn is_slug(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.ends_with('-')
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Matches `CWE-<number>`.
fn is_cwe(s: &str) -> bool {
    s.strip_prefix("CWE-")
        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// Matches a 64-character hex string (sha256 digest).
fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_rules() {
        assert!(is_slug("paynest"));
        assert!(is_slug("lab-2"));
        assert!(!is_slug(""));
        assert!(!is_slug("-lab"));
        assert!(!is_slug("lab-"));
        assert!(!is_slug("PayNest"));
        assert!(!is_slug("lab_2"));
    }

    #[test]
    fn cwe_rules() {
        assert!(is_cwe("CWE-639"));
        assert!(!is_cwe("cwe-639"));
        assert!(!is_cwe("CWE-"));
        assert!(!is_cwe("CWE-63x"));
    }

    #[test]
    fn sha256_rules() {
        assert!(is_sha256_hex(&"a".repeat(64)));
        assert!(is_sha256_hex(&"ABCDEF0123456789".repeat(4)));
        assert!(!is_sha256_hex(&"a".repeat(63)));
        assert!(!is_sha256_hex("FLAG{nope}"));
    }

    #[test]
    fn source_defaults_to_official() {
        let lab = valid_lab();
        assert_eq!(lab.source, LabSource::Official);
        assert_eq!(lab.source_label(), "Official");
        assert!(lab.trust_warning().is_none());
        assert!(!lab.is_community());
    }

    #[test]
    fn community_labs_need_a_valid_author() {
        let mut lab = valid_lab();
        lab.source = LabSource::Community;
        // Missing author.
        assert!(
            lab.validate()
                .iter()
                .any(|p| p.starts_with("author: required")),
            "{:?}",
            lab.validate()
        );
        // Invalid handle.
        for bad in ["", "   ", "has space", "semi;colon", &"x".repeat(40)] {
            lab.author = Some(bad.to_string());
            assert!(
                lab.validate().iter().any(|p| p.contains("author:")),
                "author {bad:?} must be rejected"
            );
        }
        // Valid handles.
        for good in ["jojin1709", "some-user", "a_b"] {
            lab.author = Some(good.to_string());
            assert_eq!(lab.validate(), Vec::<String>::new(), "author {good:?}");
            assert_eq!(lab.source_label(), format!("Community (@{good})"));
            assert!(lab.trust_warning().unwrap().contains(&format!("@{good}")));
        }
    }

    #[test]
    fn parses_source_and_author_from_yaml() {
        let yaml = "id: t\nname: T\ncompany: T Inc. (fictional)\ncategory: web\ndifficulty: easy\n\
             version: 1\nsummary: s\nscope: { in: [\"http://127.0.0.1:80\"] }\n\
             hosts: [t.bountylab.local]\nsource: community\nauthor: someone\n\
             bugs:\n  - id: b\n    title: t\n    severity: low\n    cwe: CWE-200\n    points: 1\n    flag_hash: \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"\n";
        let lab: Lab = serde_yaml::from_str(yaml).expect("parses");
        assert_eq!(lab.source, LabSource::Community);
        assert_eq!(lab.author.as_deref(), Some("someone"));
        // Unknown source values are refused.
        assert!(serde_yaml::from_str::<Lab>(&yaml.replace("community", "evil")).is_err());
    }

    #[test]
    fn reserved_ids_are_rejected() {
        let mut lab = valid_lab();
        for reserved in ["proxy", "template"] {
            lab.id = reserved.to_string();
            assert!(
                lab.validate().iter().any(|p| p.contains("reserved")),
                "{reserved} must be reserved"
            );
        }
        lab.id = "my-proxy-lab".to_string();
        assert_eq!(lab.validate(), Vec::<String>::new());
    }

    #[test]
    fn total_points_sums_bugs() {
        let mut lab = valid_lab();
        lab.bugs[0].points = 100;
        lab.bugs.push(Bug {
            id: "second".into(),
            title: "Second".into(),
            severity: Severity::Low,
            cwe: "CWE-79".into(),
            points: 50,
            flag_hash: "b".repeat(64),
        });
        assert_eq!(lab.total_points(), 150);
    }

    /// Minimal valid lab used by unit tests.
    pub fn valid_lab() -> Lab {
        Lab {
            id: "demolab".into(),
            name: "DemoLab".into(),
            company: "DemoCorp Inc. (fictional)".into(),
            category: "web".into(),
            difficulty: Difficulty::Easy,
            version: 1,
            summary: "A demo lab.".into(),
            scope: Scope {
                in_scope: vec!["http://demo.bountylab.local".into()],
                out: vec![],
            },
            hosts: vec!["demo.bountylab.local".into()],
            accounts: vec![],
            bugs: vec![Bug {
                id: "demo-bug".into(),
                title: "Demo bug".into(),
                severity: Severity::Low,
                cwe: "CWE-79".into(),
                points: 100,
                flag_hash: "c".repeat(64),
            }],
            hints: vec![],
            source: LabSource::Official,
            author: None,
        }
    }
}
