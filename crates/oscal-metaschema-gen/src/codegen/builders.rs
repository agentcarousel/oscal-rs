//! Generates `{Name}Builder` structs and `BuildError` for every assembly.
//!
//! ## Builder contract
//!
//! - Required fields (`Cardinality::Required`) → held as `Option<T>` in the
//!   builder; `build()` returns `Err(BuildError::MissingField)` if unset.
//! - Optional fields (`Cardinality::Optional`) → held as `Option<T>`; pass
//!   through to the struct field as-is.
//! - Collection fields (`ZeroOrMore` / `OneOrMore`) → held as `Vec<T>`; a
//!   singular setter pushes one element.
//!
//! Each setter takes `impl Into<T>` so callers can pass string literals etc.
//! The struct gains a `fn builder() -> {Name}Builder` convenience constructor.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::{
    codegen::{
        fields::{assembly_fields, FieldSpec},
        structs::assembly_type,
    },
    ir::types::{AssemblyDef, Cardinality, IrDb},
};

// ── Public entry point ────────────────────────────────────────────────────────

/// Generate a `{Name}Builder` for `def` (the shared `BuildError` is emitted
/// once per module by [`super::structs::gen_module`]).
pub fn gen_builder(def: &AssemblyDef, db: &IrDb) -> TokenStream {
    let struct_name = format_ident!("{}", assembly_type(def));
    let builder_name = format_ident!("{}Builder", struct_name);

    let fields = assembly_fields(def, db);

    let builder_field_decls: Vec<TokenStream> = fields
        .iter()
        .map(|f| {
            let ident = &f.ident;
            let inner = &f.inner_ty;
            let ty = match f.cardinality {
                Cardinality::Required | Cardinality::Optional => quote! { Option<#inner> },
                Cardinality::ZeroOrMore | Cardinality::OneOrMore => quote! { Vec<#inner> },
            };
            quote! { #ident: #ty, }
        })
        .collect();

    // Default values for the builder's new() — cannot use #[derive(Default)]
    // because some inner types (e.g. url::Url) don't implement Default.
    let new_inits: Vec<TokenStream> = fields
        .iter()
        .map(|f| {
            let ident = &f.ident;
            let default_val = match f.cardinality {
                Cardinality::ZeroOrMore | Cardinality::OneOrMore => quote! { Vec::new() },
                _ => quote! { None },
            };
            quote! { #ident: #default_val, }
        })
        .collect();

    let setters: Vec<TokenStream> = fields.iter().map(gen_setter).collect();

    let required_checks: Vec<TokenStream> = fields
        .iter()
        .filter(|f| f.cardinality == Cardinality::Required)
        .map(|f| {
            let ident = &f.ident;
            let name = &f.json_name;
            quote! {
                let #ident = self.#ident.ok_or(BuildError::MissingField(#name))?;
            }
        })
        .collect();

    // Required fields use local bindings; optional/vec fields use self.field.
    let field_inits: Vec<TokenStream> = fields
        .iter()
        .map(|f| {
            let ident = &f.ident;
            if f.cardinality == Cardinality::Required {
                quote! { #ident, }
            } else {
                quote! { #ident: self.#ident, }
            }
        })
        .collect();

    // Build doc strings with the actual type names. Doc comments inside quote! are
    // treated as string literals and do NOT interpolate proc-macro2 Ident variables,
    // so we construct the strings explicitly and emit them via #[doc = ...].
    let sn = struct_name.to_string();
    let bn = builder_name.to_string();
    let builder_doc = format!(
        "Builder for [`{sn}`].\n\nConstruct via [`{sn}::builder()`], chain setters, then call [`{bn}::build()`].",
    );
    let build_doc = format!("Consume the builder and return a fully constructed [`{sn}`].");

    quote! {
        #[doc = #builder_doc]
        #[must_use]
        #[derive(Debug)]
        pub struct #builder_name {
            #(#builder_field_decls)*
        }

        impl #builder_name {
            /// Create an empty builder with all fields unset.
            pub fn new() -> Self {
                Self { #(#new_inits)* }
            }
        }

        impl Default for #builder_name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl #builder_name {

            #(#setters)*

            #[doc = #build_doc]
            ///
            /// # Errors
            ///
            /// Returns [`BuildError::MissingField`] if any required field was not set.
            pub fn build(self) -> ::core::result::Result<#struct_name, BuildError> {
                #(#required_checks)*
                Ok(#struct_name { #(#field_inits)* })
            }
        }

        impl #struct_name {
            /// Return a new builder for this type.
            pub fn builder() -> #builder_name {
                #builder_name::new()
            }
        }
    }
}

// ── Setter generation ─────────────────────────────────────────────────────────

fn gen_setter(f: &FieldSpec) -> TokenStream {
    // The setter shares the field's identifier (keyword-escaped, e.g. `type_`).
    let ident = &f.ident;
    let fn_name = ident;
    let inner = &f.inner_ty;
    let set_doc = format!("Set the `{}` field.", f.json_name);
    let push_doc = format!("Append one entry to the `{}` collection.", f.json_name);

    match f.cardinality {
        Cardinality::Required | Cardinality::Optional => quote! {
            #[doc = #set_doc]
            pub fn #fn_name(mut self, v: impl Into<#inner>) -> Self {
                self.#ident = Some(v.into());
                self
            }
        },
        Cardinality::ZeroOrMore | Cardinality::OneOrMore => quote! {
            #[doc = #push_doc]
            pub fn #fn_name(mut self, v: impl Into<#inner>) -> Self {
                self.#ident.push(v.into());
                self
            }
        },
    }
}
