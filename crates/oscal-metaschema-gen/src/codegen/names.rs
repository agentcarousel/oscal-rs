//! Assign every generated struct a unique Rust type name.
//!
//! OSCAL reuses definition names inside different parents. For example,
//! `local-definitions` is declared inline in both `assessment-results` and
//! `result`, with different fields. Naming structs by their bare definition
//! name made the second one silently reuse the first one's struct, which
//! dropped data such as `result.local-definitions.tasks`.
//!
//! Top-level definitions keep their camel-cased name. An inline definition
//! keeps it too when the name is free or the definition that holds it has the
//! same shape. Otherwise it is prefixed with its parent's type name, for
//! example `ResultLocalDefinitions`.

use std::collections::{HashMap, HashSet};

use super::structs::type_name;
use crate::ir::types::{AssemblyDef, FieldDef, FlagInstance, IrDb, ModelItem};

/// Fill `rust_name` on every definition that becomes a struct.
pub fn assign_type_names(db: &mut IrDb) {
    let mut order: Vec<String> = db.sources.values().flatten().cloned().collect();
    let mut seen = HashSet::new();
    order.retain(|n| seen.insert(n.clone()));

    let mut claimed: HashMap<String, String> = HashMap::new();
    // Shared top-level definitions keep their bare names.
    for key in &order {
        if let Some(def) = db.assemblies.get_mut(key) {
            if *key == def.name {
                let ty = type_name(&def.name);
                claimed
                    .entry(ty.clone())
                    .or_insert_with(|| assembly_shape(def));
                def.rust_name = Some(ty);
            }
        } else if let Some(def) = db.fields.get_mut(key) {
            if *key == def.name && !def.flags.is_empty() {
                let ty = type_name(&def.name);
                claimed
                    .entry(ty.clone())
                    .or_insert_with(|| field_shape(def));
                def.rust_name = Some(ty);
            }
        }
    }
    // A module-local definition stored under `name@source` takes its module's
    // name as a prefix when the bare name is held by a different shape
    // (`SspStatement`).
    for key in &order {
        if let Some(def) = db.assemblies.get_mut(key) {
            if *key != def.name {
                let prefix = module_prefix(&def.source);
                def.rust_name = Some(claim(
                    type_name(&def.name),
                    &prefix,
                    assembly_shape(def),
                    &mut claimed,
                ));
            }
        } else if let Some(def) = db.fields.get_mut(key) {
            if *key != def.name && !def.flags.is_empty() {
                let prefix = module_prefix(&def.source);
                def.rust_name = Some(claim(
                    type_name(&def.name),
                    &prefix,
                    field_shape(def),
                    &mut claimed,
                ));
            }
        }
    }
    for name in &order {
        if let Some(def) = db.assemblies.get_mut(name) {
            let parent = def
                .rust_name
                .clone()
                .unwrap_or_else(|| type_name(&def.name));
            assign_model(&mut def.model, &parent, &mut claimed);
        }
    }
}

fn assign_model(items: &mut [ModelItem], parent: &str, claimed: &mut HashMap<String, String>) {
    for item in items {
        match item {
            ModelItem::InlineAssembly(def, _) => {
                let ty = claim(type_name(&def.name), parent, assembly_shape(def), claimed);
                assign_model(&mut def.model, &ty, claimed);
                def.rust_name = Some(ty);
            }
            ModelItem::InlineField(def, _) if !def.flags.is_empty() => {
                def.rust_name = Some(claim(
                    type_name(&def.name),
                    parent,
                    field_shape(def),
                    claimed,
                ));
            }
            ModelItem::Choice(alternatives) => assign_model(alternatives, parent, claimed),
            _ => {}
        }
    }
}

/// `oscal-ssp` → `Ssp`, `oscal-component` → `Component`.
fn module_prefix(source: &str) -> String {
    type_name(source.strip_prefix("oscal-").unwrap_or(source))
}

/// The name for a definition of `shape`: `base` when free or held by the same
/// shape, else `{parent}{base}` (numbered if that is taken too).
fn claim(
    base: String,
    parent: &str,
    shape: String,
    claimed: &mut HashMap<String, String>,
) -> String {
    let mut candidate = base.clone();
    let mut n = 1;
    loop {
        match claimed.get(&candidate) {
            None => {
                claimed.insert(candidate.clone(), shape);
                return candidate;
            }
            Some(existing) if *existing == shape => return candidate,
            Some(_) => {
                n += 1;
                candidate = if n == 2 {
                    format!("{parent}{base}")
                } else {
                    format!("{parent}{base}{n}")
                };
            }
        }
    }
}

fn flags_shape(flags: &[FlagInstance]) -> String {
    flags
        .iter()
        .map(|f| format!("{}:{}:{:?}", f.name, f.required, f.as_type))
        .collect::<Vec<_>>()
        .join(",")
}

fn assembly_shape(def: &AssemblyDef) -> String {
    format!("A[{}|{}]", flags_shape(&def.flags), model_shape(&def.model))
}

fn field_shape(def: &FieldDef) -> String {
    format!(
        "F[{}|{:?}|{:?}]",
        flags_shape(&def.flags),
        def.as_type,
        def.json_value_key
    )
}

fn model_shape(items: &[ModelItem]) -> String {
    items
        .iter()
        .map(|item| match item {
            ModelItem::AssemblyRef(r) | ModelItem::FieldRef(r) => format!(
                "r:{}:{}:{:?}:{:?}",
                r.name,
                r.effective_name(),
                r.cardinality,
                r.grouping.as_ref().map(|g| &g.name)
            ),
            ModelItem::InlineAssembly(def, card) => format!(
                "a:{}:{card:?}:{:?}:{}",
                def.name,
                def.grouping.as_ref().map(|g| &g.name),
                assembly_shape(def)
            ),
            ModelItem::InlineField(def, card) => format!(
                "f:{}:{card:?}:{:?}:{}",
                def.name,
                def.grouping.as_ref().map(|g| &g.name),
                field_shape(def)
            ),
            ModelItem::Choice(alternatives) => format!("c({})", model_shape(alternatives)),
        })
        .collect::<Vec<_>>()
        .join(";")
}
