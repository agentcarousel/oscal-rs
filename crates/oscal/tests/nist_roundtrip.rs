//! NIST's published examples deserialize into the generated types and serialize back without
//! losing any key. This guards against the generator dropping data: singular group-as names,
//! `<choice>` alternatives, flag references with children, and same-named definitions from
//! different models all lost keys before 0.2.0.

use std::collections::BTreeSet;

use oscal::generated::types::{
    AssessmentPlan, AssessmentResults, PlanOfActionAndMilestones, SystemSecurityPlan,
};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;

fn key_paths(value: &Value, prefix: &str, out: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                let path = format!("{prefix}/{key}");
                key_paths(child, &path, out);
                out.insert(path);
            }
        }
        Value::Array(items) => {
            for item in items {
                key_paths(item, &format!("{prefix}[]"), out);
            }
        }
        _ => {}
    }
}

fn assert_lossless<T: DeserializeOwned + Serialize>(file: &str, root: &str) {
    let path = format!("{}/tests/fixtures/nist/{file}", env!("CARGO_MANIFEST_DIR"));
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let typed: T = serde_json::from_value(doc[root].clone())
        .unwrap_or_else(|e| panic!("{file} does not deserialize: {e}"));
    let back = serde_json::to_value(&typed).unwrap();

    let (mut before, mut after) = (BTreeSet::new(), BTreeSet::new());
    key_paths(&doc[root], "", &mut before);
    key_paths(&back, "", &mut after);
    let lost: Vec<_> = before.difference(&after).collect();
    let added: Vec<_> = after.difference(&before).collect();
    assert!(lost.is_empty(), "{file} lost keys: {lost:#?}");
    assert!(added.is_empty(), "{file} gained keys: {added:#?}");
}

#[test]
fn assessment_results_example_round_trips() {
    assert_lossless::<AssessmentResults>(
        "ifa_assessment-results-example.json",
        "assessment-results",
    );
}

#[test]
fn assessment_plan_example_round_trips() {
    assert_lossless::<AssessmentPlan>("ifa_assessment-plan-example.json", "assessment-plan");
}

#[test]
fn poam_example_round_trips() {
    assert_lossless::<PlanOfActionAndMilestones>(
        "ifa_plan-of-action-and-milestones.json",
        "plan-of-action-and-milestones",
    );
}

#[test]
fn ssp_example_round_trips() {
    assert_lossless::<SystemSecurityPlan>("ssp-example.json", "system-security-plan");
}
