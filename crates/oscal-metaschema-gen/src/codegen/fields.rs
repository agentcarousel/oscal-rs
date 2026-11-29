//! Resolves an assembly's flags and model items into the flat list of Rust
//! fields that both struct generation ([`super::structs`]) and builder
//! generation ([`super::builders`]) consume.
//!
//! Keeping this in one place guarantees a struct and its builder always agree
//! on field names, JSON keys, and element types.

use proc_macro2::{Ident, Span, TokenStream};
use quote::{format_ident, quote};

use crate::{
    codegen::{
        serde_attrs::to_field_ident,
        structs::{assembly_type, data_type_tokens, field_type, type_name},
    },
    ir::types::{AssemblyDef, Cardinality, FieldDef, IrDb, ModelItem, ModelRef},
};

/// One Rust struct field derived from a flag or model item.
pub struct FieldSpec {
    /// JSON object key: the `<group-as>` name for collections, else the
    /// (use-)name of the definition.
    pub json_name: String,
    /// Rust field and builder-setter identifier.
    pub ident: Ident,
    /// Cardinality, relaxed for `<choice>` alternatives (see `relax`).
    pub cardinality: Cardinality,
    /// Element type `T`, before `Option<T>` / `Vec<T>` wrapping.
    pub inner_ty: TokenStream,
    /// Rustdoc text.
    pub doc: String,
}

impl FieldSpec {
    fn new(json_name: &str, cardinality: Cardinality, inner_ty: TokenStream, doc: &str) -> Self {
        Self {
            json_name: json_name.to_owned(),
            ident: Ident::new(&to_field_ident(json_name), Span::call_site()),
            cardinality,
            inner_ty,
            doc: doc.to_owned(),
        }
    }
}

/// Resolve every field of `def`: flags first (they lead in OSCAL JSON), then
/// model items in declaration order.
pub fn assembly_fields(def: &AssemblyDef, db: &IrDb) -> Vec<FieldSpec> {
    let mut out: Vec<FieldSpec> = def
        .flags
        .iter()
        .map(|flag| {
            let cardinality = if flag.required {
                Cardinality::Required
            } else {
                Cardinality::Optional
            };
            FieldSpec::new(
                &flag.name,
                cardinality,
                data_type_tokens(&flag.as_type),
                &flag.description,
            )
        })
        .collect();
    push_model_items(&def.model, false, &def.source, db, &mut out);
    out
}

/// Every inline `<define-assembly>` / `<define-field>` directly under `def`'s
/// model, including those nested in `<choice>` blocks.
pub fn inline_definitions(def: &AssemblyDef) -> Vec<InlineDef<'_>> {
    fn walk<'a>(items: &'a [ModelItem], out: &mut Vec<InlineDef<'a>>) {
        for item in items {
            match item {
                ModelItem::InlineAssembly(a, _) => out.push(InlineDef::Assembly(a)),
                ModelItem::InlineField(f, _) => out.push(InlineDef::Field(f)),
                ModelItem::Choice(alts) => walk(alts, out),
                ModelItem::AssemblyRef(_) | ModelItem::FieldRef(_) => {}
            }
        }
    }
    let mut out = Vec::new();
    walk(&def.model, &mut out);
    out
}

/// An inline definition found by [`inline_definitions`].
pub enum InlineDef<'a> {
    Assembly(&'a AssemblyDef),
    Field(&'a FieldDef),
}

/// `source` is the metaschema the items belong to; references resolve to that
/// module's local definitions first.
fn push_model_items(
    items: &[ModelItem],
    in_choice: bool,
    source: &str,
    db: &IrDb,
    out: &mut Vec<FieldSpec>,
) {
    for item in items {
        let spec = match item {
            ModelItem::AssemblyRef(r) => {
                let ty = db
                    .resolve_assembly(&r.name, source)
                    .map_or_else(|| type_name(&r.name), assembly_type);
                ref_spec(r, named_type_tokens(&ty), in_choice)
            }
            ModelItem::FieldRef(r) => ref_spec(r, field_ref_type(r, source, db), in_choice),
            ModelItem::InlineAssembly(inner, card) => FieldSpec::new(
                grouped_name(inner.grouping.as_ref(), &inner.name),
                relax(*card, in_choice),
                named_type_tokens(&assembly_type(inner)),
                &inner.description,
            ),
            ModelItem::InlineField(inner, card) => FieldSpec::new(
                grouped_name(inner.grouping.as_ref(), &inner.name),
                relax(*card, in_choice),
                field_def_type(inner),
                &inner.description,
            ),
            // A `<choice>` permits exactly one of its alternatives. In OSCAL
            // JSON each alternative is an ordinary key on the parent object,
            // so each becomes its own (optional) field.
            ModelItem::Choice(alts) => {
                push_model_items(alts, true, source, db, out);
                continue;
            }
        };
        out.push(spec);
    }
}

fn ref_spec(r: &ModelRef, inner_ty: TokenStream, in_choice: bool) -> FieldSpec {
    FieldSpec::new(
        grouped_name(r.grouping.as_ref(), r.effective_name()),
        relax(r.cardinality, in_choice),
        inner_ty,
        &r.description,
    )
}

/// The element type of a `<field ref>`: the generated struct when the field
/// carries flags, else its scalar type. Unknown fields fall back to markup
/// for prose-like names and `String` otherwise.
fn field_ref_type(r: &ModelRef, source: &str, db: &IrDb) -> TokenStream {
    match db.resolve_field(&r.name, source) {
        Some(fd) => field_def_type(fd),
        None if r.name == "remarks" || r.name.contains("prose") => {
            quote! { crate::primitives::MarkupMultiline }
        }
        None => quote! { String },
    }
}

/// A field definition's Rust type: its generated struct when it has flags
/// (OSCAL JSON then renders it as an object), else its scalar type.
fn field_def_type(fd: &FieldDef) -> TokenStream {
    if fd.flags.is_empty() {
        data_type_tokens(&fd.as_type)
    } else {
        named_type_tokens(&field_type(fd))
    }
}

fn named_type_tokens(rust_name: &str) -> TokenStream {
    let ident = format_ident!("{}", rust_name);
    quote! { #ident }
}

fn grouped_name<'a>(
    grouping: Option<&'a crate::ir::types::GroupingConfig>,
    name: &'a str,
) -> &'a str {
    grouping.map_or(name, |g| g.name.as_str())
}

/// Within a `<choice>`, only one alternative is present, so a `min-occurs="1"`
/// alternative is still absent whenever a sibling is chosen.
fn relax(card: Cardinality, in_choice: bool) -> Cardinality {
    if !in_choice {
        return card;
    }
    match card {
        Cardinality::Required => Cardinality::Optional,
        Cardinality::OneOrMore => Cardinality::ZeroOrMore,
        other => other,
    }
}
