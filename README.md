# oscal-rs

[![crates.io](https://img.shields.io/crates/v/oscal.svg)](https://crates.io/crates/oscal)
[![docs.rs](https://docs.rs/oscal/badge.svg)](https://docs.rs/oscal)
[![CI](https://github.com/agentcarousel/oscal-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/agentcarousel/oscal-rs/actions/workflows/ci.yml)

`oscal` is a Rust library for working with OSCAL JSON. Version 0.2 targets
[NIST OSCAL 1.2.3][release], including the Control Mapping model. Use it to read
and write OSCAL documents and look up controls in embedded catalogs.

[release]: https://github.com/usnistgov/OSCAL/releases/tag/v1.2.3

OSCAL is a NIST standard for exchanging security and compliance information. A
catalog lists controls. A plan records what will be assessed, and results record
what the assessment found. A system security plan describes the system and its
controls.

## How types are generated

```
[ NIST Metaschema XML ]
         │
         ▼
  oscal-metaschema-gen  ← parses XML into an IR
         │
         ▼
   quote + syn + rustfmt  ← emits syntactically valid Rust
         │
         ▼
  crates/oscal/src/generated/types.rs  ← checked in
```

The generator reads the checked-in Metaschemas. The weekly workflow checks the
latest stable NIST tag and proposes an update when the release inputs change.

## Quick Start

```toml
[dependencies]
oscal = "0.2"
```

```rust
use oscal::load_catalog;

fn main() -> Result<(), String> {
    let catalog = load_catalog("nist-800-171")?;

    for control in catalog.all_controls() {
        println!("{}: {}", control.id, control.title);
        if let Some(stmt) = control.statement() {
            println!("  {stmt}");
        }
    }
    Ok(())
}
```

### Read your own catalog

```rust
use oscal::load_catalog_from_str;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let json = std::fs::read_to_string("catalog.json")?;
    let catalog = load_catalog_from_str(&json)?;
    if let Some(control) = catalog.find_control("ac-2") {
        println!("{}", control.title);
    }
    Ok(())
}
```

For other models, deserialize the object under the OSCAL root key into the
corresponding type in `oscal::generated::types`. For example, deserialize
`mapping-collection` into `oscal::MappingCollection`. Use `oscal::OSCAL_VERSION`
to look up the model version targeted by the library. For conformance checks,
validate the complete file with its [NIST JSON schema][release] and check its
references to other documents.

## Embedded Catalogs

Eight community-authored OSCAL catalog JSON files are compiled into the binary and available
via [`load_catalog`]:

| Name | Framework |
|---|---|
| `nist-800-171` | NIST SP 800-171 Rev 3 — CUI protection (CMMC Level 2) |
| `nist-800-172` | NIST SP 800-172 Rev 3 — enhanced CUI (CMMC Level 3) |
| `nist-ai-rmf`  | NIST AI Risk Management Framework |
| `eu-ai-act`    | EU AI Act compliance controls |
| `iso-42001`    | ISO/IEC 42001 AI management system |
| `hipaa`        | HIPAA Security Rule |
| `fda-samd`     | FDA SaMD guidance controls |
| `nist-800-207` | NIST SP 800-207 Zero Trust Architecture |

## Generated Models

The crate provides Rust types for all eight OSCAL 1.2.3 models:

| OSCAL model | Top-level type |
|---|---|
| Catalog | `Catalog` |
| Component Definition | `ComponentDefinition` |
| Profile | `Profile` |
| Control Mapping | `MappingCollection` |
| System Security Plan | `SystemSecurityPlan` |
| Assessment Plan | `AssessmentPlan` |
| Assessment Results | `AssessmentResults` |
| Plan of Action and Milestones | `PlanOfActionAndMilestones` |

All types derive `Debug`, `Clone`, `PartialEq`, `Serialize`, and `Deserialize`. Every assembly
also ships a builder: `Catalog::builder()` returns a `CatalogBuilder`.

## Strong Primitive Types

OSCAL's rich data types map to Rust types that carry semantic meaning:

| OSCAL type | Rust type |
|---|---|
| `uuid` | `uuid::Uuid` |
| `date-time-with-timezone` | `chrono::DateTime<Utc>` |
| `uri` | `url::Url` |
| `uri-reference` | `oscal::UriReference` (relative-safe wrapper) |
| `markup-line` | `oscal::MarkupLine` |
| `markup-multiline` | `oscal::MarkupMultiline` |

## Regenerating Types

```bash
# Use a stable tag from https://github.com/usnistgov/OSCAL/releases.
bash scripts/update-metaschemas.sh v1.2.3
cargo test --all-features
```

## Releasing the crate

For the one-time setup, register `oscal` for [crates.io Trusted Publishing][trusted]
with repository `agentcarousel/oscal-rs`, workflow `release.yml`, and environment
`release`. Create that environment in GitHub. If it requires approval, a
reviewer must approve the publish job after the checks pass.

For each release:

1. Update the version in `crates/oscal/Cargo.toml` and add a changelog entry.
   Run `cargo fmt --all --check`, `cargo test --all-features`,
   `cargo clippy --all-targets --all-features -- -D warnings`, and
   `cargo package -p oscal` from a clean release commit.
2. Open the release PR, wait for CI, and merge it into `main`.
3. Tag the merged release commit with the matching stable tag. For 0.2.0, set
   `release_commit` to the merged PR commit SHA, then run:

   ```bash
   git fetch origin main
   git tag -a v0.2.0 "$release_commit" -m "oscal 0.2.0"
   git push origin refs/tags/v0.2.0
   ```

   Until Trusted Publishing is configured, a maintainer can instead run
   `cargo publish -p oscal` from a clean checkout of the tagged commit.

4. Watch the **Publish oscal** workflow in GitHub Actions. It checks the tag,
   reruns CI on that commit, audits the dependencies and verifies the crate
   package. The publish job receives a short-lived crates.io token after those
   checks pass. Confirm the version appears on [crates.io][crate].

[trusted]: https://crates.io/docs/trusted-publishing
[crate]: https://crates.io/crates/oscal

## Contributing

Contributions are welcome. The most useful additions are:

- Corrections to generated type mappings or serde attributes
- Additional embedded catalog JSON files for frameworks not yet covered
- Improvements to the `oscal-metaschema-gen` parser (better handling of edge cases)
- Hand-written impl blocks in `crates/oscal/src/impls.rs` for traversal utilities

Please open an issue before large structural changes.

## Origin

Extracted from [agentcarousel](https://github.com/agentcarousel/agentcarousel), a behavioral
testing and compliance attestation tool for AI agents.

## License

Licensed under either of:

- MIT license ([LICENSE-MIT](LICENSE-MIT))
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))

at your option.
