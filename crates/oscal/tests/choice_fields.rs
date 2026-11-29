//! Regression test: every alternative of a metaschema `<choice>` must
//! round-trip under its own OSCAL JSON key.
//!
//! The generator used to emit one `Option<{Parent}Choice1>` field per choice,
//! which serialized under an invalid `*-choice1` key. Choices made only of
//! inline definitions (task `timing`, profile `merge`) became empty enums, so
//! their data could not be represented at all and was silently dropped on
//! deserialize.

use oscal::generated::types::{Merge, Parameter, Party, ReviewedControls, SelectControlById, Task};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};

fn round_trip<T: Serialize + DeserializeOwned>(input: &Value) -> Value {
    let typed: T = serde_json::from_value(input.clone()).expect("valid OSCAL fragment parses");
    serde_json::to_value(&typed).expect("serializes")
}

#[test]
fn control_selection_include_all() {
    let input = json!({ "control-selections": [{ "include-all": {} }] });
    assert_eq!(round_trip::<ReviewedControls>(&input), input);
}

#[test]
fn control_selection_include_controls() {
    let input = json!({
        "control-selections": [{
            "include-controls": [{ "control-id": "ac-2" }, { "control-id": "ac-6" }]
        }]
    });
    assert_eq!(round_trip::<ReviewedControls>(&input), input);
}

#[test]
fn include_controls_buildable_through_typed_api() {
    let selection = oscal::generated::types::ControlSelection::builder()
        .include_controls(
            SelectControlById::builder()
                .control_id("ac-2")
                .build()
                .unwrap(),
        )
        .build()
        .unwrap();
    let out = serde_json::to_value(&selection).unwrap();
    assert_eq!(
        out,
        json!({ "include-controls": [{ "control-id": "ac-2" }] })
    );
}

#[test]
fn task_timing_alternatives() {
    for timing in [
        json!({ "on-date": { "date": "2026-01-01T00:00:00Z" } }),
        json!({ "within-date-range": {
            "start": "2026-01-01T00:00:00Z", "end": "2026-02-01T00:00:00Z"
        } }),
        json!({ "at-frequency": { "period": 30, "unit": "day" } }),
    ] {
        let input = json!({
            "uuid": "0b1c2d3e-4f50-4617-8293-a4b5c6d7e8f9",
            "type": "milestone",
            "title": "Re-attest",
            "timing": timing
        });
        assert_eq!(round_trip::<Task>(&input), input);
    }
}

#[test]
fn profile_merge_alternatives() {
    for merge in [
        json!({ "as-is": true }),
        json!({ "flat": {} }),
        json!({ "custom": { "groups": [{ "title": "Access Control" }] } }),
    ] {
        assert_eq!(round_trip::<Merge>(&merge), merge);
    }
}

#[test]
fn parameter_values_or_select() {
    let values = json!({ "id": "ac-1_prm_1", "values": ["daily"] });
    assert_eq!(round_trip::<Parameter>(&values), values);
    let select = json!({ "id": "ac-1_prm_2", "select": { "choice": ["a", "b"] } });
    assert_eq!(round_trip::<Parameter>(&select), select);
}

#[test]
fn party_addresses_or_location_uuids() {
    let input = json!({
        "uuid": "1d2e3f40-5162-4738-89ab-cdef01234567",
        "type": "organization",
        "location-uuids": ["2e3f4051-6273-4849-9abc-def012345678"]
    });
    assert_eq!(round_trip::<Party>(&input), input);
}
