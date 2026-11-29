//! Event-based OSCAL Metaschema XML parser.
//!
//! Uses [`quick_xml::Reader`] in streaming mode to avoid loading large XML into
//! memory. Each call to [`parse_file`] returns the definitions declared in one
//! metaschema file; [`parse_metaschema_dir`] merges all files into a single
//! [`IrDb`].
//!
//! # Parsing strategy
//!
//! The OSCAL metaschema XML uses a recursive grammar:
//! - `<METASCHEMA>` → zero or more `<define-assembly>`, `<define-field>`, `<define-flag>`
//! - `<define-assembly>` → flags + `<model>` containing nested model items
//! - `<model>` → mixed `<assembly>`, `<field>`, `<define-assembly>`, `<define-field>`, `<choice>`
//!
//! We implement a recursive-descent parser over the XML event stream. The parser
//! skips elements it does not need (`<constraint>`, `<remarks>`, `<example>`, `<prop>`) by
//! consuming their sub-trees.

use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

use anyhow::Context;
use quick_xml::{
    escape::unescape,
    events::{BytesStart, Event},
    Reader,
};

use crate::ir::types::{
    AssemblyDef, Cardinality, DataType, FieldDef, FlagDef, FlagInstance, GroupingConfig, IrDb,
    JsonGrouping, ModelItem, ModelRef,
};

// ── Public entry points ───────────────────────────────────────────────────────

/// Parse every `*.xml` file in `dir` and merge their definitions into one [`IrDb`].
///
/// Files are processed in lexicographic order for deterministic output.
///
/// # Errors
///
/// Returns an error if any file cannot be read or contains malformed XML.
pub fn parse_metaschema_dir(dir: &Path) -> anyhow::Result<IrDb> {
    let mut paths: Vec<PathBuf> = fs::read_dir(dir)
        .with_context(|| format!("cannot read metaschema dir: {}", dir.display()))?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map_or(false, |ext| ext == "xml"))
        .collect();
    paths.sort();

    let mut db = IrDb::default();
    let mut seen = HashSet::new();

    for path in &paths {
        parse_file_into(path, &mut db, &mut seen)?;
    }
    Ok(db)
}

/// Parse a single metaschema file and merge its definitions into `db`.
pub fn parse_file_into(
    path: &Path,
    db: &mut IrDb,
    seen: &mut HashSet<PathBuf>,
) -> anyhow::Result<()> {
    let canonical = path
        .canonicalize()
        .with_context(|| format!("cannot canonicalize {}", path.display()))?;
    if !seen.insert(canonical.clone()) {
        return Ok(());
    }

    let src = fs::read_to_string(&canonical)
        .with_context(|| format!("cannot read {}", canonical.display()))?;

    let mut p = MetaschemaParser::new(&src, path);
    p.parse_root(db)
        .with_context(|| format!("parse error in {}", path.display()))?;

    // Process any <import> hrefs discovered during parsing
    let imports = p.imports.clone();
    let base_dir = path.parent().unwrap_or(Path::new("."));
    for href in imports {
        let import_path = base_dir.join(&href);
        if import_path.exists() {
            parse_file_into(&import_path, db, seen)?;
        }
    }
    Ok(())
}

// ── Parser state ──────────────────────────────────────────────────────────────

struct MetaschemaParser<'src> {
    reader: Reader<&'src [u8]>,
    /// Short-name of this metaschema (from `<short-name>` element).
    short_name: String,
    /// `<import href="..."/>` hrefs to process after this file is done.
    imports: Vec<String>,
}

impl<'src> MetaschemaParser<'src> {
    fn new(src: &'src str, _path: &Path) -> Self {
        let reader = Reader::from_str(src);
        Self {
            reader,
            short_name: String::new(),
            imports: Vec::new(),
        }
    }

    // ── Root parser ───────────────────────────────────────────────────────────

    fn parse_root(&mut self, db: &mut IrDb) -> anyhow::Result<()> {
        loop {
            match self.reader.read_event()? {
                Event::Start(e) => {
                    let name = local_name(&e);
                    match name.as_str() {
                        "METASCHEMA" => {}
                        "short-name" => {
                            self.short_name = self.read_text()?;
                        }
                        "define-assembly" => {
                            let local = attr_value(&e, "scope").as_deref() == Some("local");
                            let def = self.parse_define_assembly(&e)?;
                            let existing = db.assemblies.get(&def.name).map(|d| d.source.as_str());
                            if let Some(key) =
                                definition_key(&def.name, &def.source, local, existing, |k| {
                                    db.assemblies.contains_key(k)
                                })
                            {
                                db.sources
                                    .entry(def.source.clone())
                                    .or_default()
                                    .push(key.clone());
                                db.assemblies.insert(key, def);
                            }
                        }
                        "define-field" => {
                            let local = attr_value(&e, "scope").as_deref() == Some("local");
                            let def = self.parse_define_field(&e)?;
                            let existing = db.fields.get(&def.name).map(|d| d.source.as_str());
                            if let Some(key) =
                                definition_key(&def.name, &def.source, local, existing, |k| {
                                    db.fields.contains_key(k)
                                })
                            {
                                db.sources
                                    .entry(def.source.clone())
                                    .or_default()
                                    .push(key.clone());
                                db.fields.insert(key, def);
                            }
                        }
                        "define-flag" => {
                            let def = self.parse_define_flag_top(&e)?;
                            db.flags.entry(def.name.clone()).or_insert(def);
                        }
                        _ => self.skip_element(&e)?,
                    }
                }
                Event::Empty(e) => {
                    let name = local_name(&e);
                    if name == "import" {
                        if let Some(href) = attr_value(&e, "href") {
                            self.imports.push(href);
                        }
                    }
                }
                Event::End(_) | Event::Eof => break,
                _ => {}
            }
        }
        Ok(())
    }

    // ── define-assembly ───────────────────────────────────────────────────────

    fn parse_define_assembly(&mut self, start: &BytesStart<'_>) -> anyhow::Result<AssemblyDef> {
        let name = require_attr(start, "name")?;
        let mut def = AssemblyDef {
            name,
            formal_name: String::new(),
            description: String::new(),
            root_name: None,
            flags: Vec::new(),
            model: Vec::new(),
            grouping: None,
            source: self.short_name.clone(),
            rust_name: None,
        };

        loop {
            match self.reader.read_event()? {
                Event::Start(e) => match local_name(&e).as_str() {
                    "formal-name" => def.formal_name = self.read_text()?,
                    "description" => def.description = self.read_inner_text()?,
                    "root-name" => def.root_name = Some(self.read_text()?),
                    "define-flag" => def.flags.push(self.parse_define_flag_instance(&e)?),
                    // A flag reference with children (constraints, remarks) is still a flag.
                    "flag" => def.flags.push(self.parse_flag_ref_element(&e)?),
                    "model" => def.model = self.parse_model_items("model")?,
                    _ => self.skip_element(&e)?,
                },
                Event::Empty(e) => match local_name(&e).as_str() {
                    "flag" => def.flags.push(self.parse_flag_ref(&e)?),
                    "group-as" => def.grouping = parse_group_as(&e),
                    _ => {}
                },
                Event::End(e) if local_name_end(&e) == "define-assembly" => break,
                Event::End(_) | Event::Eof => break,
                _ => {}
            }
        }
        // These alternatives are named JSON properties. Keep catalog groups
        // compatible with existing callers and expose mapping confidence fields.
        if matches!(
            (def.source.as_str(), def.name.as_str()),
            ("oscal-catalog", "group") | ("oscal-mapping-common", "confidence-score")
        ) {
            def.model = def
                .model
                .into_iter()
                .flat_map(|item| match item {
                    ModelItem::Choice(alternatives) => alternatives,
                    item => vec![item],
                })
                .collect();
        }
        Ok(def)
    }

    // ── define-field (top-level) ──────────────────────────────────────────────

    fn parse_define_field(&mut self, start: &BytesStart<'_>) -> anyhow::Result<FieldDef> {
        let name = require_attr(start, "name")?;
        let as_type = DataType::from_str(&attr_value(start, "as-type").unwrap_or_default());
        let mut def = FieldDef {
            name,
            formal_name: String::new(),
            description: String::new(),
            as_type,
            flags: Vec::new(),
            json_value_key: None,
            grouping: None,
            source: self.short_name.clone(),
            rust_name: None,
        };

        loop {
            match self.reader.read_event()? {
                Event::Start(e) => match local_name(&e).as_str() {
                    "formal-name" => def.formal_name = self.read_text()?,
                    "description" => def.description = self.read_inner_text()?,
                    "json-value-key" => def.json_value_key = Some(self.read_text()?),
                    "define-flag" => def.flags.push(self.parse_define_flag_instance(&e)?),
                    // A flag reference with children (constraints, remarks) is still a flag.
                    "flag" => def.flags.push(self.parse_flag_ref_element(&e)?),
                    _ => self.skip_element(&e)?,
                },
                Event::Empty(e) => match local_name(&e).as_str() {
                    "flag" => def.flags.push(self.parse_flag_ref(&e)?),
                    "group-as" => def.grouping = parse_group_as(&e),
                    _ => {}
                },
                Event::End(e) if local_name_end(&e) == "define-field" => break,
                Event::End(_) | Event::Eof => break,
                _ => {}
            }
        }
        Ok(def)
    }

    // ── define-flag (top-level) ───────────────────────────────────────────────

    fn parse_define_flag_top(&mut self, start: &BytesStart<'_>) -> anyhow::Result<FlagDef> {
        let name = require_attr(start, "name")?;
        let as_type = DataType::from_str(&attr_value(start, "as-type").unwrap_or_default());
        let required = attr_value(start, "required").map_or(false, |v| v == "yes");
        let mut def = FlagDef {
            name,
            formal_name: String::new(),
            description: String::new(),
            as_type,
            required,
            source: self.short_name.clone(),
        };

        loop {
            match self.reader.read_event()? {
                Event::Start(e) => match local_name(&e).as_str() {
                    "formal-name" => def.formal_name = self.read_text()?,
                    "description" => def.description = self.read_inner_text()?,
                    _ => self.skip_element(&e)?,
                },
                Event::End(e) if local_name_end(&e) == "define-flag" => break,
                Event::End(_) | Event::Eof => break,
                _ => {}
            }
        }
        Ok(def)
    }

    // ── Inline flag definition (inside assembly/field) ────────────────────────

    fn parse_define_flag_instance(
        &mut self,
        start: &BytesStart<'_>,
    ) -> anyhow::Result<FlagInstance> {
        let name = require_attr(start, "name")?;
        let as_type = DataType::from_str(&attr_value(start, "as-type").unwrap_or_default());
        let required = attr_value(start, "required").map_or(false, |v| v == "yes");
        let default = attr_value(start, "default");

        let mut inst = FlagInstance {
            name,
            as_type,
            required,
            description: String::new(),
            default,
            allowed: Vec::new(),
        };

        loop {
            match self.reader.read_event()? {
                Event::Start(e) => match local_name(&e).as_str() {
                    "description" => inst.description = self.read_inner_text()?,
                    _ => self.skip_element(&e)?,
                },
                Event::End(e) if local_name_end(&e) == "define-flag" => break,
                Event::End(_) | Event::Eof => break,
                _ => {}
            }
        }
        Ok(inst)
    }

    // ── <flag ref="..."/> ─────────────────────────────────────────────────────

    fn parse_flag_ref(&self, e: &BytesStart<'_>) -> anyhow::Result<FlagInstance> {
        let name = require_attr(e, "ref")?;
        let as_type = DataType::from_str(&attr_value(e, "as-type").unwrap_or_default());
        let required = attr_value(e, "required").map_or(false, |v| v == "yes");
        Ok(FlagInstance {
            name,
            as_type,
            required,
            description: String::new(),
            default: None,
            allowed: Vec::new(),
        })
    }

    /// Parse a non-empty `<flag ref="...">`. Its children can rename the flag in
    /// JSON with `<use-name>` (for example `subject-type` becomes `type`); other
    /// children such as constraints are skipped.
    fn parse_flag_ref_element(&mut self, start: &BytesStart<'_>) -> anyhow::Result<FlagInstance> {
        let mut inst = self.parse_flag_ref(start)?;
        loop {
            match self.reader.read_event()? {
                Event::Start(e) if local_name(&e) == "use-name" => inst.name = self.read_text()?,
                Event::Start(e) => self.skip_element(&e)?,
                Event::End(e) if local_name_end(&e) == "flag" => break,
                Event::End(_) | Event::Eof => break,
                _ => {}
            }
        }
        Ok(inst)
    }

    // ── Model parser ──────────────────────────────────────────────────────────

    /// Parse the children of a `<model>` (or a `<choice>` nested in one) until
    /// the closing `</{end_tag}>`.
    ///
    /// `<model>` and `<choice>` share one grammar: assembly/field references,
    /// inline `<define-assembly>`/`<define-field>` definitions, and (inside a
    /// model) nested `<choice>` blocks.
    fn parse_model_items(&mut self, end_tag: &str) -> anyhow::Result<Vec<ModelItem>> {
        let mut items = Vec::new();
        loop {
            match self.reader.read_event()? {
                Event::Start(e) => match local_name(&e).as_str() {
                    "assembly" => items.push(ModelItem::AssemblyRef(
                        self.parse_model_ref(&e, "assembly")?,
                    )),
                    "field" => items.push(ModelItem::FieldRef(self.parse_model_ref(&e, "field")?)),
                    "define-assembly" => {
                        let card = cardinality_of(&e);
                        items.push(ModelItem::InlineAssembly(
                            self.parse_define_assembly(&e)?,
                            card,
                        ));
                    }
                    "define-field" => {
                        let card = cardinality_of(&e);
                        items.push(ModelItem::InlineField(self.parse_define_field(&e)?, card));
                    }
                    "choice" => items.push(ModelItem::Choice(self.parse_model_items("choice")?)),
                    _ => self.skip_element(&e)?,
                },
                Event::Empty(e) => match local_name(&e).as_str() {
                    "assembly" => items.push(ModelItem::AssemblyRef(model_ref_from_attrs(&e)?)),
                    "field" => items.push(ModelItem::FieldRef(model_ref_from_attrs(&e)?)),
                    _ => {}
                },
                Event::End(e) if local_name_end(&e) == end_tag => break,
                Event::End(_) | Event::Eof => break,
                _ => {}
            }
        }
        Ok(items)
    }

    /// Parse a non-empty `<assembly>` or `<field>` model reference (has children
    /// like `<group-as>` or `<use-name>`).
    fn parse_model_ref(&mut self, start: &BytesStart<'_>, tag: &str) -> anyhow::Result<ModelRef> {
        let mut mr = model_ref_from_attrs(start)?;
        loop {
            match self.reader.read_event()? {
                Event::Empty(e) if local_name(&e) == "group-as" => {
                    mr.grouping = parse_group_as(&e);
                }
                Event::Start(e) => match local_name(&e).as_str() {
                    "use-name" => mr.use_name = Some(self.read_text()?),
                    _ => self.skip_element(&e)?,
                },
                Event::End(e) if local_name_end(&e) == tag => break,
                Event::End(_) | Event::Eof => break,
                _ => {}
            }
        }
        Ok(mr)
    }

    // ── Text helpers ──────────────────────────────────────────────────────────

    /// Read text until the next `</tag>` close, stripping inner XML tags.
    fn read_text(&mut self) -> anyhow::Result<String> {
        let mut buf = String::new();
        loop {
            match self.reader.read_event()? {
                Event::Text(t) => buf.push_str(&t.decode()?),
                Event::GeneralRef(reference) => {
                    let escaped = format!("&{};", reference.decode()?);
                    buf.push_str(&unescape(&escaped)?);
                }
                Event::CData(c) => {
                    if let Ok(s) = std::str::from_utf8(&c) {
                        buf.push_str(s);
                    }
                }
                Event::End(_) | Event::Eof => break,
                _ => {}
            }
        }
        Ok(buf.trim().to_owned())
    }

    /// Read inner text including nested element text (strips tags, keeps words).
    fn read_inner_text(&mut self) -> anyhow::Result<String> {
        let mut buf = String::new();
        let mut depth: u32 = 0;
        loop {
            match self.reader.read_event()? {
                Event::Text(t) => buf.push_str(&t.decode()?),
                Event::GeneralRef(reference) => {
                    let escaped = format!("&{};", reference.decode()?);
                    buf.push_str(&unescape(&escaped)?);
                }
                Event::CData(c) => {
                    if let Ok(s) = std::str::from_utf8(&c) {
                        buf.push_str(s);
                    }
                }
                Event::Start(_) => depth += 1,
                Event::End(_) => {
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                }
                Event::Eof => break,
                _ => {}
            }
        }
        Ok(buf.split_whitespace().collect::<Vec<_>>().join(" "))
    }

    /// Consume and discard an element and all its descendants.
    fn skip_element(&mut self, start: &BytesStart<'_>) -> anyhow::Result<()> {
        let tag = local_name(start);
        let mut depth: u32 = 1;
        loop {
            match self.reader.read_event()? {
                Event::Start(_) => depth += 1,
                Event::End(e) => {
                    depth -= 1;
                    if depth == 0 && local_name_end(&e) == tag {
                        break;
                    }
                }
                Event::Eof => break,
                _ => {}
            }
        }
        Ok(())
    }
}

// ── XML helpers ───────────────────────────────────────────────────────────────

fn local_name(e: &BytesStart<'_>) -> String {
    let raw = e.local_name();
    String::from_utf8_lossy(raw.as_ref()).into_owned()
}

fn local_name_end(e: &quick_xml::events::BytesEnd<'_>) -> String {
    let raw = e.local_name();
    String::from_utf8_lossy(raw.as_ref()).into_owned()
}

/// The IR key for a top-level definition, or `None` when it duplicates one
/// already recorded (the same definition re-read through an import).
///
/// A `scope="local"` definition is visible only in its own metaschema, so two
/// modules may define different assemblies with the same name (the component
/// and SSP models both define `statement`). The first keeps the bare name; a
/// later local definition from another module is keyed `name@source`, and
/// references from that module resolve to it first (see [`qualified_key`]).
fn definition_key(
    name: &str,
    source: &str,
    local: bool,
    existing_source: Option<&str>,
    taken: impl Fn(&str) -> bool,
) -> Option<String> {
    match existing_source {
        None => Some(name.to_owned()),
        Some(existing) if local && existing != source => {
            let key = qualified_key(name, source);
            (!taken(&key)).then_some(key)
        }
        Some(_) => None,
    }
}

/// The key of a module-local definition that shares its name with another
/// module's definition.
pub(crate) fn qualified_key(name: &str, source: &str) -> String {
    format!("{name}@{source}")
}

fn attr_value(e: &BytesStart<'_>, key: &str) -> Option<String> {
    e.attributes()
        .filter_map(|a| a.ok())
        .find(|a| {
            let k = a.key.local_name();
            k.as_ref() == key.as_bytes()
        })
        .and_then(|a| {
            let value = std::str::from_utf8(&a.value).ok()?;
            unescape(value).ok().map(|v| v.into_owned())
        })
}

fn require_attr(e: &BytesStart<'_>, key: &str) -> anyhow::Result<String> {
    attr_value(e, key).ok_or_else(|| {
        anyhow::anyhow!(
            "element <{}> missing required attribute '{key}'",
            String::from_utf8_lossy(e.local_name().as_ref())
        )
    })
}

/// Cardinality from an element's `min-occurs` / `max-occurs` attributes.
fn cardinality_of(e: &BytesStart<'_>) -> Cardinality {
    let min = attr_value(e, "min-occurs");
    let max = attr_value(e, "max-occurs");
    Cardinality::from_min_max(min.as_deref(), max.as_deref())
}

/// A model reference built from the attributes of an `<assembly>` / `<field>`
/// element; children (`<group-as>`, `<use-name>`) are filled in by the caller.
fn model_ref_from_attrs(e: &BytesStart<'_>) -> anyhow::Result<ModelRef> {
    Ok(ModelRef {
        name: require_attr(e, "ref")?,
        use_name: attr_value(e, "use-name"),
        cardinality: cardinality_of(e),
        grouping: None,
        description: String::new(),
    })
}

fn parse_group_as(e: &BytesStart<'_>) -> Option<GroupingConfig> {
    let name = attr_value(e, "name")?;
    let in_json = attr_value(e, "in-json")
        .as_deref()
        .map(JsonGrouping::from_str)
        .unwrap_or(JsonGrouping::SingletonOrArray);
    Some(GroupingConfig { name, in_json })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_refs_with_children_keep_their_use_name() {
        let xml = r#"<METASCHEMA>
            <short-name>example</short-name>
            <define-assembly name="subject-reference">
                <flag ref="subject-uuid" required="yes"/>
                <flag ref="subject-type" required="yes">
                    <use-name>type</use-name>
                    <constraint><allowed-values><enum value="party">A party.</enum></allowed-values></constraint>
                </flag>
            </define-assembly>
        </METASCHEMA>"#;
        let mut db = IrDb::default();
        MetaschemaParser::new(xml, Path::new("example.xml"))
            .parse_root(&mut db)
            .unwrap();
        let flags: Vec<(&str, bool)> = db.assemblies["subject-reference"]
            .flags
            .iter()
            .map(|f| (f.name.as_str(), f.required))
            .collect();
        assert_eq!(flags, vec![("subject-uuid", true), ("type", true)]);
    }

    #[test]
    fn reads_xml_references_with_surrounding_whitespace() {
        let xml = r#"<METASCHEMA>
            <short-name>example</short-name>
            <define-assembly name="controls">
                <formal-name>Search &amp; Review</formal-name>
                <description>Read &lt;input&gt; and <em>check</em> &#x2713;.</description>
            </define-assembly>
        </METASCHEMA>"#;
        let mut db = IrDb::default();
        MetaschemaParser::new(xml, Path::new("example.xml"))
            .parse_root(&mut db)
            .unwrap();
        let controls = &db.assemblies["controls"];
        assert_eq!(controls.formal_name, "Search & Review");
        assert_eq!(controls.description, "Read <input> and check ✓.");
    }
}
