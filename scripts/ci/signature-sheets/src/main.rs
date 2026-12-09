//! Signature-sheet checker (C001-T-008).
//!
//! 1. Extracts every fenced `rust` block of the signature sheets C001-IF-001 (`oxigent-api.md`)
//!    and C001-IF-002 (`oxigent-protocol-api.md`) and parses it with `syn` as a Rust file.
//! 2. Collects the items each block documents: top-level items, enum variants, trait items,
//!    inherent methods (`Type::method`), trait implementations (`Type: Trait`) and derives.
//! 3. Looks each one up in the rustdoc JSON of the sheet's crate (`<doc-dir>/<crate>.json`,
//!    written by `cargo rustdoc -- -Z unstable-options --output-format json`).
//!
//! Items not implemented yet are listed in the allow file, one `<crate>::<item>` per line; later
//! tasks shrink it to empty. An allow entry whose item now exists is an error too, so the file
//! never hides progress.
//!
//! 4. Error surface (C001-TS-01087, C001-T-132; C001-IF-001 §13 "Scope of the one error enum"):
//!    from the rustdoc JSON of `oxigent`, every public function and inherent method defined in
//!    `oxigent` that returns `Result` (also through `impl Future<Output = Result<…>>`) and the
//!    `Item` of every `Stream` implemented for a type of `oxigent` must have the error type
//!    `oxigent::Error`; items re-exported from `oxigent-protocol` are defined there and left out.
//!    The list must hold `Client::connect`, `Client::send`, `Client::interrupt`,
//!    `OptionsBuilder::build` and the stream returned by `query`.
//!
//! Usage: `signature-sheets [--parse-only] [--doc-dir DIR] [--allow FILE] [--write-allow]`
//! (run from the repository root).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::Value;

const SPEC: &str = ".sdd/_archive/001-porting-anthropic-agents-sdk-from-ts-to/10-spec/50-interfaces";
/// Sheet file name and the crate whose rustdoc JSON documents it.
const SHEETS: [(&str, &str); 2] = [
    ("oxigent-api.md", "oxigent"),
    ("oxigent-protocol-api.md", "oxigent_protocol"),
];
const DEFAULT_ALLOW: &str = "scripts/ci/signature-sheets/allow.txt";

struct Args {
    parse_only: bool,
    doc_dir: PathBuf,
    allow: PathBuf,
    write_allow: bool,
    spec: PathBuf,
}

fn args() -> Result<Args, String> {
    let mut args = Args {
        parse_only: false,
        doc_dir: PathBuf::from("target/doc"),
        allow: PathBuf::from(DEFAULT_ALLOW),
        write_allow: false,
        spec: PathBuf::from(SPEC),
    };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--parse-only" => args.parse_only = true,
            "--write-allow" => args.write_allow = true,
            "--doc-dir" => args.doc_dir = it.next().ok_or("--doc-dir needs a value")?.into(),
            "--allow" => args.allow = it.next().ok_or("--allow needs a value")?.into(),
            "--spec" => args.spec = it.next().ok_or("--spec needs a value")?.into(),
            other => return Err(format!("unknown argument {other:?}")),
        }
    }
    Ok(args)
}

/// The fenced `rust` blocks of a Markdown text, with the line of each opening fence.
fn rust_blocks(text: &str) -> Vec<(usize, String)> {
    let mut blocks = Vec::new();
    let mut current: Option<(usize, String)> = None;
    for (n, line) in text.lines().enumerate() {
        match &mut current {
            None if line.starts_with("```rust") => current = Some((n + 1, String::new())),
            Some(_) if line.starts_with("```") => blocks.extend(current.take()),
            Some((_, body)) => {
                body.push_str(line);
                body.push('\n');
            }
            None => {}
        }
    }
    blocks
}

fn last_segment(path: &syn::Path) -> String {
    path.segments
        .last()
        .map(|s| s.ident.to_string())
        .unwrap_or_default()
}

fn type_name(ty: &syn::Type) -> Option<String> {
    match ty {
        syn::Type::Path(p) => Some(last_segment(&p.path)),
        _ => None,
    }
}

fn derives(attrs: &[syn::Attribute], name: &str, out: &mut BTreeSet<String>) {
    for attr in attrs.iter().filter(|a| a.path().is_ident("derive")) {
        let _ = attr.parse_nested_meta(|meta| {
            out.insert(format!("{name}: {}", last_segment(&meta.path)));
            Ok(())
        });
    }
}

/// The items a parsed block documents.
fn documented_items(file: &syn::File) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for item in &file.items {
        match item {
            syn::Item::Struct(s) => {
                let name = s.ident.to_string();
                derives(&s.attrs, &name, &mut out);
                out.insert(name);
            }
            syn::Item::Enum(e) => {
                let name = e.ident.to_string();
                derives(&e.attrs, &name, &mut out);
                for v in &e.variants {
                    out.insert(format!("{name}::{}", v.ident));
                }
                out.insert(name);
            }
            syn::Item::Union(u) => {
                out.insert(u.ident.to_string());
            }
            syn::Item::Trait(t) => {
                let name = t.ident.to_string();
                for ti in &t.items {
                    let member = match ti {
                        syn::TraitItem::Fn(f) => Some(f.sig.ident.to_string()),
                        syn::TraitItem::Const(c) => Some(c.ident.to_string()),
                        syn::TraitItem::Type(t) => Some(t.ident.to_string()),
                        _ => None,
                    };
                    if let Some(m) = member {
                        out.insert(format!("{name}::{m}"));
                    }
                }
                out.insert(name);
            }
            syn::Item::Type(t) => {
                out.insert(t.ident.to_string());
            }
            syn::Item::Fn(f) => {
                out.insert(f.sig.ident.to_string());
            }
            syn::Item::Const(c) => {
                out.insert(c.ident.to_string());
            }
            syn::Item::Static(s) => {
                out.insert(s.ident.to_string());
            }
            syn::Item::Macro(m) => {
                if let Some(ident) = &m.ident {
                    out.insert(ident.to_string());
                }
            }
            syn::Item::Impl(i) => {
                let Some(ty) = type_name(&i.self_ty) else {
                    continue;
                };
                if let Some((_, trait_path, _)) = &i.trait_ {
                    out.insert(format!("{ty}: {}", last_segment(trait_path)));
                    continue;
                }
                for ii in &i.items {
                    let member = match ii {
                        syn::ImplItem::Fn(f) => Some(f.sig.ident.to_string()),
                        syn::ImplItem::Const(c) => Some(c.ident.to_string()),
                        syn::ImplItem::Type(t) => Some(t.ident.to_string()),
                        _ => None,
                    };
                    if let Some(m) = member {
                        out.insert(format!("{ty}::{m}"));
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// What the rustdoc JSON of the workspace crates provides.
#[derive(Default)]
struct Documented {
    /// Crate → public top-level names (items and re-exports) of that crate.
    names: HashMap<String, HashSet<String>>,
    /// `Type::member` and `Type: Trait` keys from every crate.
    members: HashSet<String>,
}

fn str_at<'a>(v: &'a Value, keys: &[&str]) -> Option<&'a str> {
    let mut cur = v;
    for k in keys {
        cur = cur.get(*k)?;
    }
    cur.as_str()
}

fn path_last(s: &str) -> String {
    s.rsplit("::").next().unwrap_or(s).to_owned()
}

fn load_rustdoc(doc: &mut Documented, krate: &str, json: &Value) {
    let Some(index) = json.get("index").and_then(Value::as_object) else {
        return;
    };
    let root_crate = json.get("crate_id").and_then(Value::as_u64).unwrap_or(0);
    let item = |id: &Value| -> Option<&Value> {
        let key = match id {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        index.get(&key)
    };
    let names = doc.names.entry(krate.to_owned()).or_default();
    for it in index.values() {
        let local = it.get("crate_id").and_then(Value::as_u64) == Some(root_crate);
        let public = it.get("visibility").and_then(Value::as_str) == Some("public");
        let Some(inner) = it.get("inner").and_then(Value::as_object) else {
            continue;
        };
        let Some((kind, body)) = inner.iter().next() else {
            continue;
        };
        let name = it.get("name").and_then(Value::as_str);
        if local && public {
            if kind == "use" {
                if let Some(n) = str_at(body, &["name"]) {
                    names.insert(n.to_owned());
                }
            } else if let Some(n) = name {
                names.insert(n.to_owned());
            }
        }
        let Some(owner) = name else { continue };
        let ids = |field: &str| body.get(field).and_then(Value::as_array).cloned();
        if let Some(variants) = ids("variants") {
            for v in variants.iter().filter_map(item) {
                if let Some(n) = v.get("name").and_then(Value::as_str) {
                    doc.members.insert(format!("{owner}::{n}"));
                }
            }
        }
        if kind == "trait"
            && let Some(items) = ids("items")
        {
            for m in items.iter().filter_map(item) {
                if let Some(n) = m.get("name").and_then(Value::as_str) {
                    doc.members.insert(format!("{owner}::{n}"));
                }
            }
        }
        if let Some(impls) = ids("impls") {
            for imp in impls.iter().filter_map(item) {
                let Some(body) = imp.get("inner").and_then(|i| i.get("impl")) else {
                    continue;
                };
                let trait_name = body
                    .get("trait")
                    .filter(|t| !t.is_null())
                    .and_then(|t| str_at(t, &["path"]).or_else(|| str_at(t, &["name"])));
                if let Some(t) = trait_name {
                    doc.members.insert(format!("{owner}: {}", path_last(t)));
                    continue;
                }
                for m in body
                    .get("items")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(item)
                {
                    if let Some(n) = m.get("name").and_then(Value::as_str) {
                        doc.members.insert(format!("{owner}::{n}"));
                    }
                }
            }
        }
    }
}

/// The items that C001-TS-01087 requires in the error-surface list.
const REQUIRED_SURFACE: [&str; 5] = [
    "Client::connect",
    "Client::send",
    "Client::interrupt",
    "OptionsBuilder::build",
    "query: stream",
];

/// The rustdoc id of a JSON id value, as the key of `index`.
fn id_key(id: &Value) -> String {
    match id {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// The error type of a `Result` type, also inside `impl Future<Output = Result<…>>`: `Some(type)`
/// for a fallible type, `None` otherwise.
fn result_error(ty: &Value) -> Option<&Value> {
    if let Some(path) = ty.get("resolved_path") {
        if path_last(path.get("path")?.as_str()?) != "Result" {
            return None;
        }
        let args = path
            .get("args")?
            .get("angle_bracketed")?
            .get("args")?
            .as_array()?;
        // `Result<T>` of an alias hides the error type: reported as itself, never `Error`.
        return Some(args.get(1).and_then(|a| a.get("type")).unwrap_or(ty));
    }
    for bound in ty.get("impl_trait")?.as_array()? {
        let trait_ = bound.get("trait_bound")?.get("trait")?;
        if path_last(trait_.get("path")?.as_str()?) != "Future" {
            continue;
        }
        let constraints = trait_
            .get("args")?
            .get("angle_bracketed")?
            .get("constraints")?
            .as_array()?;
        for c in constraints {
            if c.get("name").and_then(Value::as_str) == Some("Output") {
                return result_error(c.get("binding")?.get("equality")?.get("type")?);
            }
        }
    }
    None
}

/// C001-TS-01087: (the fallible items listed, the items whose error type is not `oxigent::Error`).
fn error_surface(json: &Value) -> (BTreeSet<String>, Vec<String>) {
    let mut listed = BTreeSet::new();
    let mut wrong = Vec::new();
    let Some(index) = json.get("index").and_then(Value::as_object) else {
        return (listed, vec!["the rustdoc JSON has no index".to_owned()]);
    };
    let local = |it: &Value| it.get("crate_id").and_then(Value::as_u64) == Some(0);
    let public = |it: &Value| it.get("visibility").and_then(Value::as_str) == Some("public");
    let kind =
        |it: &Value| -> Option<String> { it.get("inner")?.as_object()?.keys().next().cloned() };
    let error_id = index.iter().find_map(|(key, it)| {
        (local(it)
            && public(it)
            && kind(it).as_deref() == Some("enum")
            && it.get("name").and_then(Value::as_str) == Some("Error"))
        .then(|| key.clone())
    });
    let Some(error_id) = error_id else {
        return (listed, vec!["no public enum oxigent::Error".to_owned()]);
    };
    fn check(
        listed: &mut BTreeSet<String>,
        wrong: &mut Vec<String>,
        error_id: &str,
        name: String,
        error: &Value,
    ) {
        let ok = error
            .get("resolved_path")
            .and_then(|p| p.get("id"))
            .is_some_and(|id| id_key(id) == error_id);
        if !ok {
            wrong.push(format!("{name}: error type {error}"));
        }
        listed.insert(name);
    }
    // Types with a `Stream` impl, by id.
    let mut streams: HashSet<String> = HashSet::new();
    // Free functions: local functions that no impl or trait holds as an item (functions of
    // private modules reach the crate root through `use` items only).
    let mut members: HashSet<String> = HashSet::new();
    for it in index.values().filter(|it| local(it)) {
        let items = match kind(it).as_deref() {
            Some("impl") => &it["inner"]["impl"]["items"],
            Some("trait") => &it["inner"]["trait"]["items"],
            _ => continue,
        };
        for id in items.as_array().into_iter().flatten() {
            members.insert(id_key(id));
        }
    }
    let free: HashSet<String> = index
        .iter()
        .filter(|(key, it)| {
            local(it) && kind(it).as_deref() == Some("function") && !members.contains(*key)
        })
        .map(|(key, _)| key.clone())
        .collect();
    for (key, it) in index {
        if !local(it) {
            continue;
        }
        match kind(it).as_deref() {
            Some("function") if free.contains(key) && public(it) => {
                let name = it["name"].as_str().unwrap_or("?").to_owned();
                if let Some(error) = result_error(&it["inner"]["function"]["sig"]["output"]) {
                    check(&mut listed, &mut wrong, &error_id, name, error);
                }
            }
            Some("impl") => {
                let body = &it["inner"]["impl"];
                let for_ = &body["for"]["resolved_path"];
                let Some(owner_id) = for_.get("id").map(id_key) else {
                    continue;
                };
                if !index.get(&owner_id).is_some_and(local) {
                    continue;
                }
                let owner = path_last(for_["path"].as_str().unwrap_or("?"));
                let items = body["items"].as_array().cloned().unwrap_or_default();
                let trait_ = body.get("trait").filter(|t| !t.is_null());
                match trait_.and_then(|t| t.get("path")).and_then(Value::as_str) {
                    None => {
                        for m in items.iter().filter_map(|i| index.get(&id_key(i))) {
                            if !public(m) || kind(m).as_deref() != Some("function") {
                                continue;
                            }
                            let name = format!("{owner}::{}", m["name"].as_str().unwrap_or("?"));
                            if let Some(error) =
                                result_error(&m["inner"]["function"]["sig"]["output"])
                            {
                                check(&mut listed, &mut wrong, &error_id, name, error);
                            }
                        }
                    }
                    Some(path) if path_last(path) == "Stream" => {
                        for m in items.iter().filter_map(|i| index.get(&id_key(i))) {
                            if m.get("name").and_then(Value::as_str) != Some("Item") {
                                continue;
                            }
                            streams.insert(owner_id.clone());
                            match result_error(&m["inner"]["assoc_type"]["type"]) {
                                Some(error) => check(
                                    &mut listed,
                                    &mut wrong,
                                    &error_id,
                                    format!("{owner}: stream"),
                                    error,
                                ),
                                None => wrong.push(format!(
                                    "{owner}: stream item {} is not a Result",
                                    m["inner"]["assoc_type"]["type"]
                                )),
                            }
                        }
                    }
                    Some(_) => {}
                }
            }
            _ => {}
        }
    }
    // The stream returned by `query`.
    let query_stream = index.iter().any(|(key, it)| {
        free.contains(key)
            && local(it)
            && it.get("name").and_then(Value::as_str) == Some("query")
            && it["inner"]["function"]["sig"]["output"]["resolved_path"]
                .get("id")
                .is_some_and(|id| streams.contains(&id_key(id)))
    });
    if query_stream {
        listed.insert("query: stream".to_owned());
    }
    (listed, wrong)
}

fn read_allow(path: &Path) -> BTreeSet<String> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

fn main() -> ExitCode {
    let args = match args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    let mut failures = 0usize;
    let mut total_blocks = 0usize;
    // Crate → documented items.
    let mut wanted: Vec<(String, BTreeSet<String>)> = Vec::new();
    for (sheet, krate) in SHEETS {
        let path = args.spec.join(sheet);
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("error: cannot read {}: {e}", path.display());
                return ExitCode::from(2);
            }
        };
        let mut items = BTreeSet::new();
        for (line, body) in rust_blocks(&text) {
            total_blocks += 1;
            match syn::parse_file(&body) {
                Ok(file) => items.extend(documented_items(&file)),
                Err(e) => {
                    failures += 1;
                    eprintln!(
                        "error: {}:{line}: rust block does not parse: {e}",
                        path.display()
                    );
                }
            }
        }
        wanted.push((krate.to_owned(), items));
    }
    println!(
        "{} of {total_blocks} rust blocks parse",
        total_blocks - failures
    );
    if args.parse_only {
        return if failures == 0 {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }

    let mut doc = Documented::default();
    let mut surface_failures = 0usize;
    for (krate, _) in &wanted {
        let path = args.doc_dir.join(format!("{krate}.json"));
        let json: Value = match std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))
        {
            Ok(j) => j,
            Err(e) => {
                eprintln!("error: rustdoc JSON {}: {e}", path.display());
                return ExitCode::from(2);
            }
        };
        load_rustdoc(&mut doc, krate, &json);
        if krate == "oxigent" {
            let (listed, wrong) = error_surface(&json);
            for w in &wrong {
                eprintln!("error: C001-TS-01087: {w} is not oxigent::Error");
            }
            for required in REQUIRED_SURFACE {
                if !listed.contains(required) {
                    eprintln!("error: C001-TS-01087: {required} is not in the error-surface list");
                    surface_failures += 1;
                }
            }
            surface_failures += wrong.len();
            println!(
                "error surface of oxigent: {} fallible items, {} with another error type",
                listed.len(),
                wrong.len()
            );
        }
    }

    let allow = read_allow(&args.allow);
    let mut missing = BTreeSet::new();
    let mut checked = 0usize;
    for (krate, items) in &wanted {
        let names = doc.names.get(krate).cloned().unwrap_or_default();
        for key in items {
            checked += 1;
            let found = if key.contains("::") || key.contains(": ") {
                doc.members.contains(key)
            } else {
                names.contains(key)
            };
            if !found {
                missing.insert(format!("{krate}::{key}"));
            }
        }
    }
    if args.write_allow {
        let mut text = String::from(
            "# Signature-sheet items not implemented yet (C001-T-008). One <crate>::<item> per line.\n\
             # Later tasks remove their lines; the checker fails on a line whose item exists.\n",
        );
        for m in &missing {
            let _ = writeln!(text, "{m}");
        }
        if let Err(e) = std::fs::write(&args.allow, text) {
            eprintln!("error: cannot write {}: {e}", args.allow.display());
            return ExitCode::from(2);
        }
        println!(
            "wrote {} entries to {}",
            missing.len(),
            args.allow.display()
        );
    }
    let unexpected: Vec<_> = missing.difference(&allow).collect();
    let stale: Vec<_> = allow.difference(&missing).collect();
    for m in &unexpected {
        eprintln!("error: documented in a signature sheet but missing from the rustdoc JSON: {m}");
    }
    for s in &stale {
        eprintln!(
            "error: {s} exists now; remove it from {}",
            args.allow.display()
        );
    }
    println!(
        "{checked} documented items checked: {} found, {} allowed as not implemented yet, {} missing, {} stale allow entries",
        checked - missing.len(),
        missing.len() - unexpected.len(),
        unexpected.len(),
        stale.len()
    );
    if failures == 0 && surface_failures == 0 && unexpected.is_empty() && stale.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
