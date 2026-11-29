//! Regression test: collections declared by an *inline* `<define-assembly>` /
//! `<define-field>` with a `<group-as>` child must serialize under the group-as
//! name (e.g. `methods`, `control-selections`, `related-findings`, `origins`),
//! exactly as the OSCAL JSON schema requires.
//!
//! The generator used to honor `<group-as>` only on `<assembly ref>` /
//! `<field ref>`, so these fields round-tripped valid OSCAL JSON into invalid
//! output: the plural key was silently ignored on input and a singular key was
//! emitted on output.

use oscal::generated::types::{Metadata, Observation, PoamItem, ReviewedControls};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};

fn round_trip<T: Serialize + DeserializeOwned>(input: &Value) -> Value {
    let typed: T = serde_json::from_value(input.clone()).expect("valid OSCAL fragment parses");
    serde_json::to_value(&typed).expect("serializes")
}

#[test]
fn observation_methods_and_types() {
    let input = json!({
        "uuid": "6f6e9b1a-3d1c-4c55-9c62-5d7f1b2a3c4d",
        "description": "Behavioral test run.",
        "methods": ["TEST"],
        "types": ["finding"],
        "collected": "2026-01-01T00:00:00Z"
    });
    let out = round_trip::<Observation>(&input);
    assert_eq!(out["methods"], json!(["TEST"]), "{out}");
    assert_eq!(out["types"], json!(["finding"]), "{out}");
    assert!(
        out.get("method").is_none() && out.get("type").is_none(),
        "{out}"
    );
}

#[test]
fn reviewed_controls_control_selections() {
    let input = json!({
        "control-selections": [{ "description": "Controls exercised by tests." }]
    });
    let out = round_trip::<ReviewedControls>(&input);
    assert_eq!(
        out["control-selections"], input["control-selections"],
        "{out}"
    );
    assert!(out.get("control-selection").is_none(), "{out}");
}

#[test]
fn poam_item_related_findings_and_origins() {
    let input = json!({
        "title": "Remediate gap",
        "description": "No coverage.",
        "origins": [{ "actors": [{
            "type": "tool",
            "actor-uuid": "0b9f6c3e-1a2b-4c3d-8e9f-0a1b2c3d4e5f"
        }]}],
        "related-findings": [{ "finding-uuid": "1c2d3e4f-5a6b-4c7d-8e9f-0a1b2c3d4e5f" }]
    });
    let out = round_trip::<PoamItem>(&input);
    assert_eq!(out["origins"], input["origins"], "{out}");
    assert_eq!(out["related-findings"], input["related-findings"], "{out}");
    assert!(
        out.get("origin").is_none() && out.get("related-finding").is_none(),
        "{out}"
    );
}

#[test]
fn metadata_parties_roles_revisions() {
    let input = json!({
        "title": "Doc",
        "last-modified": "2026-01-01T00:00:00Z",
        "version": "1.0",
        "oscal-version": "1.1.2",
        "roles": [{ "id": "assessor", "title": "Assessor" }],
        "parties": [{ "uuid": "2d3e4f5a-6b7c-4d8e-9f0a-1b2c3d4e5f6a", "type": "organization" }],
        "revisions": [{ "version": "0.9" }]
    });
    let out = round_trip::<Metadata>(&input);
    for key in ["roles", "parties", "revisions"] {
        assert_eq!(out[key], input[key], "{key}: {out}");
    }
    for key in ["role", "party", "revision"] {
        assert!(
            out.get(key).is_none(),
            "unexpected singular key {key}: {out}"
        );
    }
}
