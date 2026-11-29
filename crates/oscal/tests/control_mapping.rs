use oscal::{MappingCollection, OSCAL_VERSION};
use serde_json::json;

#[test]
fn control_mapping_preserves_numeric_confidence_and_coverage() {
    let id = "fc9d5951-1384-4154-802e-4fed77ccb34d";
    let mapping = json!({
        "uuid": id,
        "metadata": {
            "title": "Example control mapping",
            "last-modified": "2026-11-29T00:00:00Z",
            "version": "1",
            "oscal-version": OSCAL_VERSION
        },
        "provenance": {
            "method": "human",
            "matching-rationale": "semantic",
            "status": "complete",
            "mapping-description": "Compares two example catalogs.",
            "confidence-score": { "percentage": 0.9 },
            "coverage": { "target-coverage": 0.75 }
        },
        "mappings": [{
            "uuid": id,
            "source-resource": { "type": "catalog", "href": "source.json" },
            "target-resource": { "type": "catalog", "href": "target.json" },
            "maps": [{
                "uuid": id,
                "relationship": "equivalent-to",
                "sources": [{ "type": "control", "id-ref": "a1" }],
                "targets": [{ "type": "control", "id-ref": "b1" }],
                "confidence-score": { "category": "high" }
            }]
        }]
    });
    let parsed: MappingCollection = serde_json::from_value(mapping.clone()).unwrap();
    let actual = serde_json::to_value(parsed).unwrap();
    assert_eq!(actual["provenance"], mapping["provenance"]);
    assert_eq!(actual["mappings"], mapping["mappings"]);
}
