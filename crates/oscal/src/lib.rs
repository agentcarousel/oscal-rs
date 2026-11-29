//! OSCAL (Open Security Controls Assessment Language) Rust types.
//!
//! Read and write OSCAL JSON with Rust types generated from the
//! [NIST OSCAL 1.2.3 Metaschemas][release]. The crate covers the eight document
//! models, including [`MappingCollection`] for Control Mapping.
//!
//! Use [`load_catalog`] for an embedded community catalog or
//! [`load_catalog_from_str`] to read a complete catalog JSON document.
//! For another model, deserialize the object under its OSCAL root key into
//! the corresponding type in [`generated::types`]. For a conformance check,
//! validate the complete JSON document with the NIST schema for its model and
//! review references to other OSCAL documents.
//!
//! [release]: https://github.com/usnistgov/OSCAL/releases/tag/v1.2.3
//!
//! # Quick start
//!
//! ```rust
//! use oscal::load_catalog;
//!
//! # fn main() -> Result<(), String> {
//! let catalog = load_catalog("nist-800-171")?;
//! println!("Controls: {}", catalog.all_controls().len());
//! # Ok(())
//! # }
//! ```

#![warn(clippy::all, clippy::pedantic, clippy::cargo)]
#![allow(
    clippy::multiple_crate_versions,
    clippy::module_name_repetitions,
    clippy::wildcard_imports
)]
#![forbid(unsafe_code)]

pub mod catalogs;
pub mod generated;
mod impls;
pub mod primitives;

pub use generated::types::{Catalog, MappingCollection};

/// NIST OSCAL model version targeted by the generated Rust types.
pub const OSCAL_VERSION: &str = "1.2.3";
pub use primitives::{MarkupLine, MarkupMultiline, UriReference};

/// Load an embedded OSCAL catalog by short name.
///
/// Short names: `nist-800-171`, `nist-800-172`, `nist-ai-rmf`, `eu-ai-act`,
/// `iso-42001`, `hipaa`, `fda-samd`, `nist-800-207`.
///
/// # Errors
///
/// Returns an error string if `name` is unknown or if the embedded JSON fails
/// to parse.
pub fn load_catalog(name: &str) -> Result<Catalog, String> {
    let json = catalogs::embedded_catalog_json(name)
        .ok_or_else(|| format!("unknown embedded catalog '{name}'"))?;
    load_catalog_from_str(json)
}

/// Parse an OSCAL catalog document from a JSON string.
///
/// Accepts a complete JSON document with a top-level `catalog` key.
/// Use the matching NIST JSON schema to validate the document's constraints.
///
/// # Errors
/// Returns an error string if Serde cannot deserialize the document as a catalog.
pub fn load_catalog_from_str(json: &str) -> Result<Catalog, String> {
    let doc: CatalogDoc =
        serde_json::from_str(json).map_err(|e| format!("catalog parse error: {e}"))?;
    Ok(doc.catalog)
}

#[derive(serde::Deserialize)]
struct CatalogDoc {
    catalog: Catalog,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_catalog_from_str_parses_external_json() {
        let json = catalogs::embedded_catalog_json("hipaa").unwrap();
        let catalog = load_catalog_from_str(json).unwrap();
        assert_ne!(catalog.all_controls().len(), 0, "catalog has no controls");
    }

    #[test]
    fn load_catalog_from_str_rejects_invalid_json() {
        assert!(load_catalog_from_str("not json").is_err());
    }
}
