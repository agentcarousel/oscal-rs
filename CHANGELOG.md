# Changelog

## Unreleased

## 0.2.0 — 2026-11-29

This release targets NIST OSCAL 1.2.3 and fixes the generator so that every NIST example document
round-trips without losing data. It renames many public fields and changes several types. See
**Breaking changes**.

### Added

- Generate Rust models from OSCAL 1.2.3, including the Control Mapping model (`MappingCollection`).
- `OSCAL_VERSION`: the OSCAL model version the types were generated from.
- `tests/nist_roundtrip.rs`: NIST's published Assessment Results, Assessment Plan, POA&M and SSP
  examples deserialize and serialize back with no key lost or added. The fixtures are in
  `tests/fixtures/nist/`.
- A tag-triggered release workflow that reruns CI, audits dependencies and verifies the package
  before publishing with crates.io Trusted Publishing.

### Fixed

- **Inline collections use their OSCAL JSON names.** The generator ignored `<group-as>` on inline
  definitions, so collections such as `methods`, `control-selections` and `parties` serialized under
  singular keys that the OSCAL schema rejects. Valid input lost those collections on deserialize.
- **`<choice>` alternatives are ordinary optional fields.** They used to serialize under literal
  `*-choice1` keys, and choices built only from inline definitions became empty enums that dropped
  data (task timing, profile merge).
- **Flag references with children are kept.** A `<flag ref>` that carried constraints or a
  `<use-name>` was skipped, which dropped required flags such as `subject-reference.type` and
  `statement.statement-id`.
- **Same-named definitions get their own types.**
  - Inline definitions with the same name in different parents shared one struct. For example,
    `result.local-definitions` reused the document-level struct and lost `tasks`.
  - The component and SSP models' module-local `control-implementation`, `implemented-requirement`
    and `statement` collided, so the NIST SSP example failed to parse.
- **Regeneration is idempotent.** The `Group` controls/groups flattening is now generated rather
  than hand-edited, so the generated code matches the generator byte for byte.
- The Metaschema generator uses the patched quick-xml 0.41 release.

### Breaking changes

- **Renamed fields and builder setters** (singular to group-as name):
  - `Activity.step→steps`, `Alter.add→adds`, `Alter.remove→removes`
  - `AssessmentAssets.assessment_platform→assessment_platforms`, `AssessmentLog.entry→entries`
  - `AssessmentPlatform.uses_component→uses_components`
  - `AssessmentSubjectPlaceholder.source→sources`
  - `BackMatter.resource→resources`
  - `Categorization.information_type_id→information_type_ids`
  - `Characterization.facet→facets`
  - `Entry.related_response→related_responses`
  - `Export.responsibility→responsibilities`
  - `InformationType.categorization→categorizations`
  - `InventoryItem.implemented_component→implemented_components`
  - `Location.url→urls`
  - `Metadata.location→locations`, `Metadata.party→parties`, `Metadata.revision→revisions`,
    `Metadata.role→roles`
  - `Modify.alter→alters`, `Modify.set_parameter→set_parameters`
  - `Observation.method→methods`, `Observation.type_→types`
  - `OscalResult.attestation→attestations`
  - `ParameterConstraint.test→tests`
  - `Party.external_id→external_ids`, `Party.member_of_organization→member_of_organizations`
  - `PoamItem.origin→origins`, `PoamItem.related_finding→related_findings`
  - `Resource.rlink→rlinks`
  - `Response.required_asset→required_assets`
  - `ReviewedControls.control_selection→control_selections`,
    `ReviewedControls.control_objective_selection→control_objective_selections`
  - `Risk.mitigating_factor→mitigating_factors`, `RiskLog.entry→entries`
  - `SelectControlById.statement_id→statement_ids`, `SetParameter.value→values`
  - `SystemImplementation.leveraged_authorization→leveraged_authorizations`
  - `SystemInformation.information_type→information_types`
  - `Task.associated_activity→associated_activities`, `Task.dependency→dependencies`
- **Choice fields replaced by their alternatives:**
  - `ControlSelection`, `Import`, `InsertControls`: `include_all`, `include_controls`
  - `ControlObjectiveSelection`: `include_all`, `include_objectives`
  - `AssessmentSubject`: `include_all`, `include_subjects`
  - `Merge`: `as_is`, `custom`, `flat`
  - `Parameter`: `select`, `values`
  - `Party`: `addresses`, `location_uuids`
  - `Timing`: `at_frequency`, `on_date`, `within_date_range`
- **New fields for flags that used to be dropped:** `type_` on `Address`, `DefinedComponent`,
  `SelectSubjectById`, `SubjectReference` and `SystemComponent`; `Link.media_type`;
  `Statement.statement_id`; `LocalObjective.control_id`.
- **Types now distinct from a same-named definition:**
  - `AssessmentPlan.local_definitions` is `AssessmentPlanLocalDefinitions`.
  - `AssessmentResults.local_definitions` is `AssessmentResultsLocalDefinitions`.
  - `OscalResult.local_definitions` is `OscalResultLocalDefinitions`.
  - `FindingTarget.status` is `FindingTargetStatus`.
  - `SystemComponent.status` is `SystemComponentStatus`.
  - `SystemSecurityPlan.control_implementation` is `SspControlImplementation`, with
    `SspImplementedRequirement` and `SspStatement`.
  - Also new: `AssessmentLogEntry`, `ModifySetParameter`, `PoamItemOrigin`.
- **`Resource.base64`** is the `Base64` struct (value plus `filename` and `media-type`), not a string.
- **Removed:** structs for flagless fields, which were never used as field types (`AddrLine`,
  `Remarks`, `Version` and others). Also removed: the deprecated `GroupChoice1` enum. Use `Group`'s
  `groups` and `controls` fields.

## 0.1.2 — 2026-11-28

### Added

- A Cargo feature per embedded catalog, named after it (`eu-ai-act`, `nist-ai-rmf`, `iso-42001`,
  `hipaa`, `fda-samd`, `nist-800-207`, `nist-800-171`, `nist-800-172`), all on by default. The
  features choose which catalogs `available()` lists. Every catalog's JSON is still compiled
  into the binary, whatever features are enabled.
- `EMBEDDED_CATALOGS` and `available()`: the embedded catalogs, for catalog pickers.
- `Catalog::find_control`: look up one control by id.
- `load_catalog_from_str`: parse catalog JSON from a string.

### Changed

- Builder documentation names the struct each builder produces.

### Deprecated

- `generated::types::GroupChoice1`. Nothing has used it since 0.1.1 gave `Group` flat `controls`
  and `groups` fields. It will be removed in 0.2.

### Fixed

- **ISO/IEC 42001 catalog:** control numbering and titles now match the official Annex A,
  including A.4.1, A.6.1.5 and A.6.2.4 (event logs).
- **EU AI Act catalog:** the Article 9 testing citations and the Annex IV references are corrected.
- Broken intra-doc links in `catalogs.rs`.

## 0.1.1 — 2026-06-03

### Fixed

- `Group` has flat `controls` and `groups` fields, matching OSCAL's JSON. 0.1.0 modelled them as
  a `group_choice1` enum that never deserialized, so `Catalog::all_controls()` missed every
  control nested in a group.

## 0.1.0 — 2026-06-02

Initial release. Extracted from [agentcarousel](https://github.com/agentcarousel/agentcarousel).

### Types

All seven OSCAL document models are covered, generated from NIST OSCAL Metaschema 1.2.2:
`Catalog`, `ComponentDefinition`, `Profile`, `SystemSecurityPlan`, `AssessmentPlan`,
`AssessmentResults`, `PlanOfActionAndMilestones`, plus all shared common types.

### Primitives

Strong types for OSCAL's rich data types: `MarkupLine`, `MarkupMultiline`, `UriReference`.
Fields typed `uuid`, `date-time-with-timezone`, and `uri` map to `uuid::Uuid`,
`chrono::DateTime<Utc>`, and `url::Url` respectively.

### Builders

Every assembly ships a `{Name}Builder` with setter methods and a `build()` method that
validates required fields.

### Embedded Catalogs

Eight community-authored OSCAL catalog JSON files compiled into the binary:
`nist-800-171`, `nist-800-172`, `nist-ai-rmf`, `eu-ai-act`, `iso-42001`, `hipaa`,
`fda-samd`, `nist-800-207`.

### Generator

`oscal-metaschema-gen`: a CLI that parses NIST OSCAL Metaschema XML files and emits
`crates/oscal/src/generated/types.rs` via `quote` + `syn` + `rustfmt`.
