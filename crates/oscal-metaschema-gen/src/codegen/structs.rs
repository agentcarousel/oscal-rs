//! Generates Rust struct and enum token streams from [`AssemblyDef`] / [`FieldDef`].

use std::collections::HashSet;

use heck::ToUpperCamelCase;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::{
    codegen::{
        fields::{assembly_fields, inline_definitions, FieldSpec, InlineDef},
        serde_attrs::{field_serde_attr, to_field_ident},
    },
    ir::types::{AssemblyDef, Cardinality, DataType, FieldDef, FlagInstance, IrDb},
};

// ── Public entry point ────────────────────────────────────────────────────────

/// Generate the full token stream for one output module.
///
/// `names` is the list of assembly/field names assigned to this module, in
/// emission order.
pub fn gen_module(module_name: &str, names: &[String], db: &IrDb) -> anyhow::Result<TokenStream> {
    let mut tokens = TokenStream::new();

    let mod_doc =
        format!("Generated OSCAL types for the `{module_name}` model. Do not edit by hand.");
    tokens.extend(quote! {
        #![doc = #mod_doc]
        // Generated code — many clippy lints are intentionally suppressed.
        #![allow(
            clippy::all,
            clippy::pedantic,
            clippy::nursery,
            unused_imports,
            unused_mut,
            unreachable_code,
            dead_code
        )]
        use serde::{Deserialize, Serialize};
    });

    // One shared BuildError per module — all builders in this module reference it.
    tokens.extend(quote! {
        /// Error returned when a required field was not set before calling `build()`.
        #[derive(Debug, thiserror::Error, PartialEq, Eq)]
        pub enum BuildError {
            #[error("missing required field: {0}")]
            MissingField(&'static str),
        }
    });

    // Track emitted struct names to prevent duplicates from inline definitions.
    let mut emitted: HashSet<String> = HashSet::new();

    for name in names {
        if let Some(def) = db.assemblies.get(name.as_str()) {
            emit_assembly(def, db, &mut emitted, &mut tokens);
        } else if let Some(def) = db.fields.get(name.as_str()) {
            emit_field_struct(def, &mut emitted, &mut tokens);
        }
    }

    Ok(tokens)
}

// ── Assembly → struct + builder ───────────────────────────────────────────────

/// Emit the struct and builder for `def`, preceded by any inline definitions
/// it declares (including those inside `<choice>` blocks). Names already in
/// `emitted` are skipped.
fn emit_assembly(
    def: &AssemblyDef,
    db: &IrDb,
    emitted: &mut HashSet<String>,
    tokens: &mut TokenStream,
) {
    if !emitted.insert(assembly_type(def)) {
        return; // already generated (e.g. multiple sources define the same name)
    }
    for inline in inline_definitions(def) {
        match inline {
            InlineDef::Assembly(a) => emit_assembly(a, db, emitted, tokens),
            InlineDef::Field(f) => emit_field_struct(f, emitted, tokens),
        }
    }
    tokens.extend(gen_struct(def, db));
    tokens.extend(crate::codegen::builders::gen_builder(def, db));
}

/// Emit a struct for a field definition that carries flags (OSCAL JSON renders
/// those as objects). Flagless fields map straight to a scalar type.
fn emit_field_struct(def: &FieldDef, emitted: &mut HashSet<String>, tokens: &mut TokenStream) {
    if !def.flags.is_empty() && emitted.insert(field_type(def)) {
        tokens.extend(gen_field_struct(def));
    }
}

fn gen_struct(def: &AssemblyDef, db: &IrDb) -> TokenStream {
    let struct_name = format_ident!("{}", assembly_type(def));
    let doc = &def.description;
    let field_tokens = assembly_fields(def, db).into_iter().map(|f| {
        let FieldSpec {
            json_name,
            ident,
            cardinality,
            inner_ty,
            doc,
        } = f;
        let wrapped = wrap_type(inner_ty, cardinality);
        let serde_attr = field_serde_attr(&json_name, cardinality);
        quote! {
            #[doc = #doc]
            #serde_attr
            pub #ident: #wrapped,
        }
    });

    quote! {
        #[doc = #doc]
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub struct #struct_name {
            #(#field_tokens)*
        }
    }
}

fn gen_flag_field(flag: &FlagInstance) -> TokenStream {
    let ident = format_ident!("{}", to_field_ident(&flag.name));
    let ty = data_type_tokens(&flag.as_type);
    let cardinality = if flag.required {
        Cardinality::Required
    } else {
        Cardinality::Optional
    };
    let wrapped = wrap_type(ty, cardinality);
    let serde_attr = field_serde_attr(&flag.name, cardinality);
    let doc = &flag.description;

    quote! {
        #[doc = #doc]
        #serde_attr
        pub #ident: #wrapped,
    }
}

// ── Field struct (for define-field with flags) ────────────────────────────────

fn gen_field_struct(def: &FieldDef) -> TokenStream {
    let struct_name = format_ident!("{}", field_type(def));
    let doc = &def.description;
    let value_ty = data_type_tokens(&def.as_type);
    let mut fields: Vec<TokenStream> = Vec::new();

    for flag in &def.flags {
        fields.push(gen_flag_field(flag));
    }
    let json_value_key = def.json_value_key.as_deref().unwrap_or("$value");
    fields.push(quote! {
        #[serde(rename = #json_value_key, skip_serializing_if = "Option::is_none")]
        pub value: Option<#value_ty>,
    });

    // No #[derive(Default)] — some field types (e.g. url::Url) don't implement Default.
    quote! {
        #[doc = #doc]
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub struct #struct_name {
            #(#fields)*
        }
    }
}

// ── Type mapping ──────────────────────────────────────────────────────────────

/// Map an OSCAL [`DataType`] to its Rust token representation.
#[must_use]
pub fn data_type_tokens(dt: &DataType) -> TokenStream {
    match dt {
        DataType::Uuid => quote! { uuid::Uuid },
        DataType::DateTimeWithTimezone => quote! { chrono::DateTime<chrono::Utc> },
        DataType::Date | DataType::DateWithTimezone => quote! { chrono::NaiveDate },
        DataType::DateTime => quote! { String },
        DataType::Uri => quote! { url::Url },
        DataType::UriReference => quote! { crate::primitives::UriReference },
        DataType::Boolean => quote! { bool },
        DataType::Integer => quote! { i64 },
        DataType::NonNegativeInteger | DataType::PositiveInteger => quote! { u64 },
        DataType::Decimal => quote! { f64 },
        DataType::MarkupLine => quote! { crate::primitives::MarkupLine },
        DataType::MarkupMultiline => quote! { crate::primitives::MarkupMultiline },
        _ => quote! { String },
    }
}

/// Wrap a type token in `Option<T>` or `Vec<T>` based on cardinality.
#[must_use]
pub fn wrap_type(inner: TokenStream, card: Cardinality) -> TokenStream {
    match card {
        Cardinality::Required => inner,
        Cardinality::Optional => quote! { Option<#inner> },
        Cardinality::ZeroOrMore | Cardinality::OneOrMore => quote! { Vec<#inner> },
    }
}

// ── Identifier helpers ────────────────────────────────────────────────────────

/// The Rust type name for an OSCAL definition name.
/// The Rust type name of an assembly struct (see `codegen::names`).
pub fn assembly_type(def: &AssemblyDef) -> String {
    def.rust_name
        .clone()
        .unwrap_or_else(|| type_name(&def.name))
}

/// The Rust type name of a flagged field struct (see `codegen::names`).
pub fn field_type(def: &FieldDef) -> String {
    def.rust_name
        .clone()
        .unwrap_or_else(|| type_name(&def.name))
}

pub fn type_name(oscal_name: &str) -> String {
    sanitize_type_name(&oscal_name.to_upper_camel_case())
}

/// Rust standard library type names that must not be used as generated struct names.
const RESERVED_TYPE_NAMES: &[&str] = &[
    "Result", "Option", "Box", "Vec", "String", "Error", "Iterator", "Future", "Read", "Write",
    "Drop", "Clone", "Copy", "Default", "Debug", "Display", "Send", "Sync", "Sized", "From",
    "Into", "Hash", "Eq", "Ord",
];

/// Rename a generated struct/enum name if it conflicts with a Rust built-in.
/// Uses an `Oscal` prefix to disambiguate (e.g. `Result` → `OscalResult`).
#[must_use]
pub fn sanitize_type_name(camel: &str) -> String {
    if RESERVED_TYPE_NAMES.contains(&camel) {
        format!("Oscal{camel}")
    } else {
        camel.to_owned()
    }
}
