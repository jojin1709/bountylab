//! The signed lab index (`index.json` + `index.json.minisig`).
//!
//! Every `bountylab update` verifies the index signature against the
//! project's embedded minisign public key before trusting any of it:
//! lab ids, archive URLs and sha256 digests all come from this file.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::LabError;

/// Index format version.
pub const INDEX_VERSION: u32 = 1;

/// BountyLab's minisign public key. The matching secret key lives in a
/// GitHub Actions secret (never in this repo).
pub const PUBLIC_KEY: &str = "RWSgsRtCoP4WcciRdxJDTezBbatQLd4een+GgHV58f3mYRxl9ldHjJ0j";

/// One lab available for download.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LabEntry {
    /// Lab slug (matches `lab.yml`).
    pub id: String,
    /// Display name.
    pub name: String,
    /// `lab.yml` version; a bigger number replaces the local copy.
    pub version: u32,
    /// Where the lab archive (tar.gz) can be downloaded.
    pub archive_url: String,
    /// Lowercase sha256 hex of the archive bytes.
    pub archive_sha256: String,
    /// Compose service → GHCR image reference with digest.
    #[serde(default)]
    pub images: BTreeMap<String, String>,
}

/// The whole index.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Index {
    /// Format version ([`INDEX_VERSION`]).
    pub version: u32,
    /// ISO-8601 timestamp of the last generation.
    pub generated_at: String,
    /// Every published lab.
    pub labs: Vec<LabEntry>,
}

impl Index {
    /// Parse index JSON text.
    pub fn parse(text: &str) -> Result<Self, LabError> {
        let index: Self = serde_json::from_str(text).map_err(|e| LabError::IndexParse {
            detail: e.to_string(),
        })?;
        if index.version != INDEX_VERSION {
            return Err(LabError::IndexParse {
                detail: format!(
                    "unsupported index version {} (expected {INDEX_VERSION})",
                    index.version
                ),
            });
        }
        Ok(index)
    }

    /// Serialize back to pretty JSON (used by the release workflow).
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("index serializes") + "\n"
    }

    /// Entry for a lab id.
    pub fn find(&self, id: &str) -> Option<&LabEntry> {
        self.labs.iter().find(|lab| lab.id == id)
    }
}

/// Verify `signature_text` over the exact `index_text` bytes using the
/// embedded public key. Any mismatch is an error.
pub fn verify_signature(index_text: &str, signature_text: &str) -> Result<(), LabError> {
    use minisign_verify::{PublicKey, Signature};

    let key = PublicKey::from_base64(PUBLIC_KEY).map_err(|e| LabError::SignatureInvalid {
        detail: format!("embedded public key is invalid: {e}"),
    })?;
    let signature = Signature::decode(signature_text).map_err(|e| LabError::SignatureInvalid {
        detail: format!("malformed signature: {e}"),
    })?;
    key.verify(index_text.as_bytes(), &signature, true)
        .map_err(|e| LabError::SignatureInvalid {
            detail: format!("signature does not match: {e}"),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test fixture signed by the project key (legacy Ed25519 format).
    const FIXTURE_INDEX: &str = r#"{"version":1,"generated_at":"2026-01-01T00:00:00Z","labs":[{"id":"hello","name":"Hello Lab","version":1,"archive_url":"https://example.invalid/hello-1.tar.gz","archive_sha256":"aaaa","images":{}}]}"#;

    const FIXTURE_SIG: &str = "untrusted comment: signature from minisign secret key\n\
RWSgsRtCoP4WcTg3bEb7i1yxQbnSOSLPfWtGw3zQLxSqWh5btzMEFIh3B+cuMgv1igSOGY8rS8DQfzZCceRfodmyYNWzDYs7iAE=\n\
trusted comment: timestamp:1797603174\tfile:index.json\n\
f8NsMVZ9voyg369lEBTlKu8ch+fY2EY3tuS97c37qSmd3xwnS64ht0g2Y5Cs3pKnUlh59aIzDtg9pd6rxmkvDw==\n";

    #[test]
    fn parses_a_valid_index() {
        let index = Index::parse(FIXTURE_INDEX).expect("fixture parses");
        assert_eq!(index.version, INDEX_VERSION);
        assert_eq!(index.labs.len(), 1);
        let hello = index.find("hello").expect("hello entry");
        assert_eq!(hello.version, 1);
        assert_eq!(hello.name, "Hello Lab");
        assert!(index.find("nope").is_none());
    }

    #[test]
    fn rejects_bad_json_and_versions() {
        assert!(Index::parse("{ not json").is_err());
        assert!(Index::parse(r#"{"version":2,"generated_at":"x","labs":[]}"#).is_err());
        // Unknown fields are refused (typo protection).
        assert!(Index::parse(r#"{"version":1,"generated_at":"x","labs":[],"extra":1}"#).is_err());
    }

    #[test]
    fn roundtrips_through_json() {
        let index = Index::parse(FIXTURE_INDEX).unwrap();
        let again = Index::parse(&index.to_json()).unwrap();
        assert_eq!(index, again);
    }

    #[test]
    fn verifies_the_signed_fixture() {
        verify_signature(FIXTURE_INDEX, FIXTURE_SIG).expect("real signature must verify");
    }

    #[test]
    fn rejects_tampered_content() {
        let tampered = FIXTURE_INDEX
            .replace("\"version\":1", "\"version\":1 ")
            .replace("Hello Lab", "Evil Lab");
        assert!(verify_signature(&tampered, FIXTURE_SIG).is_err());
        // A flipped byte in the signature also fails.
        let bad_sig = FIXTURE_SIG.replace("RWSgsRtCoP4WcTg3", "RWSgsRtCoP4WcTg4");
        assert!(verify_signature(FIXTURE_INDEX, &bad_sig).is_err());
        // Garbage signature text fails cleanly.
        assert!(verify_signature(FIXTURE_INDEX, "not a signature").is_err());
    }
}
