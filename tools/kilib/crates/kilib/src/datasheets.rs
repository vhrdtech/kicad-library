//! Replaces the `mx3:` links of `Datasheet` fields (`LIB-39`, dropped) by what the part's `Mpn1` has in mx3: the
//! vendor URL of its `Datasheet Url` fact, else an empty `Datasheet`. The KiCad datasheet handler opens the library's
//! document of the `Mpn` fields on its own, so a symbol no longer names them in its link.
//!
//! The URLs come from `mx3 part params --mpn M... --facts --json` ([`Urls::add_params`]); this module never talks to
//! mx3. A symbol (`.kicad_sym`), a placed symbol and its `lib_symbols` copy (`.kicad_sch`) are all rewritten from
//! their own `Mpn1`. A `Datasheet` that is not an `mx3:` link is left as it is.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::migrate::{Edit, apply_edits};
use crate::sexpr::{self, Node};

/// How an `mx3:` link starts (any case).
pub const SCHEME: &str = "mx3:";

/// The name of the definition holding a part's datasheet URL in mx3.
const URL_DEFINITION: &str = "Datasheet Url";

/// The field a part's URL is looked up by.
const MPN_FIELD: &str = "Mpn1";

/// Whether a `Datasheet` is an `mx3:` link.
pub fn is_link(text: &str) -> bool {
    text.trim().get(..SCHEME.len()).is_some_and(|s| s.eq_ignore_ascii_case(SCHEME))
}

/// Datasheet URLs by MPN.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Urls(BTreeMap<String, String>);

impl Urls {
    /// Adds what an `mx3 part params --json` answer holds: for each result the `Datasheet Url` value that is not
    /// retracted and is a web address. Returns how many MPNs got one.
    pub fn add_params(&mut self, json: &str) -> Result<usize, String> {
        let root: Value = serde_json::from_str(json).map_err(|e| format!("not JSON: {e}"))?;
        let results = root
            .get("results")
            .and_then(Value::as_array)
            .ok_or("no `results` list: not an `mx3 part params --json` answer")?;
        let mut added = 0;
        for r in results {
            let Some(mpn) = r.pointer("/mpn/mpn").and_then(Value::as_str) else { continue };
            let values = r.get("values").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
            let url = values
                .iter()
                .filter(|v| names_url(v) && v.get("retracted") != Some(&Value::Bool(true)))
                .find_map(url_of);
            if let Some(url) = url {
                self.0.insert(mpn.trim().to_owned(), url);
                added += 1;
            }
        }
        Ok(added)
    }

    /// The URL of `mpn`.
    pub fn get(&self, mpn: &str) -> Option<&str> {
        self.0.get(mpn.trim()).map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

fn names_url(v: &Value) -> bool {
    let is = |k: &str| v.get(k).and_then(Value::as_str).is_some_and(|n| n.eq_ignore_ascii_case(URL_DEFINITION));
    is("name") || is("label") || v.get("key").and_then(Value::as_str) == Some("datasheet_url")
}

/// The web address of a resolved value: its `Str`, else its raw text.
fn url_of(v: &Value) -> Option<String> {
    let value = v.get("value");
    let text = value.and_then(Value::as_str).or_else(|| value.and_then(|s| s.get("Str")).and_then(Value::as_str));
    let web = |t: &&str| t.starts_with("https://") || t.starts_with("http://");
    text.filter(web).or_else(|| v.get("raw").and_then(Value::as_str).filter(web)).map(|t| t.trim().to_owned())
}

/// One rewritten `Datasheet`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// The symbol's library name, or its designator when placed.
    pub symbol: String,
    pub mpn: String,
    pub old: String,
    /// Empty when mx3 holds no URL.
    pub new: String,
}

fn property<'a>(sym: &'a Node, name: &str) -> Option<&'a Node> {
    sym.children("property").find(|p| p.arg(0).is_some_and(|n| n.eq_ignore_ascii_case(name)))
}

/// The symbols of a library or a schematic, nested copies included, with a label for each.
fn symbols(root: &Node) -> Result<Vec<(String, &Node)>, String> {
    let mut out = Vec::new();
    match root.head() {
        Some("kicad_symbol_lib") => out.extend(root.children("symbol").map(|s| (s.arg(0).unwrap_or("").to_owned(), s))),
        Some("kicad_sch") => {
            if let Some(cache) = root.child("lib_symbols") {
                out.extend(cache.children("symbol").map(|s| (s.arg(0).unwrap_or("").to_owned(), s)));
            }
            for s in root.children("symbol") {
                let r = property(s, "Reference").and_then(|p| p.arg(1)).unwrap_or("");
                out.push((r.to_owned(), s));
            }
        }
        _ => return Err("not a symbol library or a schematic".to_owned()),
    }
    Ok(out)
}

/// The `Mpn1` of each symbol (without a link too), for `mx3 part params`.
pub fn mpns(text: &str) -> Result<Vec<String>, String> {
    let root = sexpr::parse(text).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for (_, s) in symbols(&root)? {
        let linked = property(s, "Datasheet").and_then(|p| p.arg(1)).is_some_and(is_link);
        let mpn = property(s, MPN_FIELD).and_then(|p| p.arg(1)).map_or("", str::trim);
        if linked && !mpn.is_empty() {
            out.push(mpn.to_owned());
        }
    }
    Ok(out)
}

/// The edits that replace every `mx3:` `Datasheet` of `text`, and what each did.
pub fn run(text: &str, urls: &Urls) -> Result<(Vec<Edit>, Vec<Change>), String> {
    let root = sexpr::parse(text).map_err(|e| e.to_string())?;
    let mut edits = Vec::new();
    let mut changes = Vec::new();
    for (symbol, s) in symbols(&root)? {
        let Some(ds) = property(s, "Datasheet") else { continue };
        let old = ds.arg(1).unwrap_or("");
        let Some(value) = ds.items().get(2).filter(|v| v.as_atom().is_some()) else { continue };
        if !is_link(old) {
            continue;
        }
        let mpn = property(s, MPN_FIELD).and_then(|p| p.arg(1)).map_or("", str::trim);
        let new = if mpn.is_empty() { "" } else { urls.get(mpn).unwrap_or("") };
        edits.push(Edit { range: value.span(), text: sexpr::quote(new) });
        changes.push(Change { symbol, mpn: mpn.to_owned(), old: old.to_owned(), new: new.to_owned() });
    }
    edits.sort_by_key(|e| e.range.start);
    Ok((edits, changes))
}

/// One file and what the replacement makes of it.
#[derive(Debug, Clone)]
pub struct Item {
    pub path: PathBuf,
    pub old: String,
    pub new: Option<String>,
    pub changes: Vec<Change>,
    pub error: Option<String>,
}

/// Every `.kicad_sym` and `.kicad_sch` under `paths` (files, or folders searched), sorted, read.
pub fn collect(paths: &[PathBuf]) -> Vec<PathBuf> {
    fn walk(p: &Path, out: &mut Vec<PathBuf>) {
        if p.is_file() {
            if p.extension().is_some_and(|e| e == "kicad_sym" || e == "kicad_sch") {
                out.push(p.to_path_buf());
            }
            return;
        }
        let Ok(rd) = std::fs::read_dir(p) else { return };
        for e in rd.flatten() {
            if !e.file_name().to_string_lossy().starts_with('.') {
                walk(&e.path(), out);
            }
        }
    }
    let mut files = Vec::new();
    for p in paths {
        walk(p, &mut files);
    }
    files.sort();
    files.dedup();
    files
}

/// What the replacement makes of each file under `paths`.
pub fn plan(paths: &[PathBuf], urls: &Urls) -> Vec<Item> {
    collect(paths)
        .into_iter()
        .map(|path| {
            let mut item = Item { path, old: String::new(), new: None, changes: Vec::new(), error: None };
            match std::fs::read_to_string(&item.path) {
                Err(e) => item.error = Some(e.to_string()),
                Ok(old) => {
                    match run(&old, urls) {
                        Ok((edits, changes)) => {
                            item.new = (!edits.is_empty()).then(|| apply_edits(&old, &edits));
                            item.changes = changes;
                        }
                        Err(e) => item.error = Some(e),
                    }
                    item.old = old;
                }
            }
            item
        })
        .collect()
}

/// Writes every changed file; refuses when a file changed since [`plan`] read it. Returns how many.
pub fn apply(items: &[Item]) -> Result<usize, String> {
    let changes: Vec<(&Item, &String)> = items.iter().filter_map(|i| Some((i, i.new.as_ref()?))).collect();
    for (i, _) in &changes {
        let now = std::fs::read_to_string(&i.path).map_err(|e| format!("{}: {e}", i.path.display()))?;
        if now != i.old {
            return Err(format!("{} changed since it was read; run again", i.path.display()));
        }
    }
    for (i, new) in &changes {
        std::fs::write(&i.path, new).map_err(|e| format!("{}: {e}", i.path.display()))?;
    }
    Ok(changes.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PARAMS: &str = r#"{"unknown_keys": [], "results": [
        {"mpn": {"manufacturer": null, "mpn": "TPS2116DRLR"}, "part": {"Found": {"id": 1, "pn": "TPS2116DRLR"}},
         "values": [
          {"name": "Resistance", "value": {"Str": "x"}, "raw": "10k"},
          {"name": "Datasheet Url", "key": null, "value": {"Str": "https://www.ti.com/lit/ds/symlink/tps2116.pdf"}, "raw": "ignored", "retracted": false}],
         "missing": []},
        {"mpn": {"manufacturer": null, "mpn": "OLD1"}, "part": "NotFound",
         "values": [{"name": "Datasheet Url", "value": {"Str": "https://old.example/ds.pdf"}, "retracted": true}], "missing": []},
        {"mpn": {"manufacturer": null, "mpn": "NONE1"}, "part": "NotFound", "values": [], "missing": ["datasheet_url"]}
    ]}"#;

    fn prop(name: &str, value: &str) -> String {
        format!("\t\t(property \"{name}\" \"{value}\"\n\t\t\t(at 0 0 0)\n\t\t)\n")
    }

    fn lib(symbols: &[(&str, &str, &str)]) -> String {
        let mut s = String::from("(kicad_symbol_lib\n\t(version 20251024)\n");
        for (name, ds, mpn) in symbols {
            s += &format!("\t(symbol \"{name}\"\n");
            s += &(prop("Reference", "U") + &prop("Datasheet", ds) + &prop("Mpn1", mpn) + &prop("Mpn2", "ALT"));
            s += "\t)\n";
        }
        s + ")\n"
    }

    fn urls() -> Urls {
        let mut u = Urls::default();
        assert_eq!(u.add_params(PARAMS), Ok(1));
        u
    }

    #[test]
    fn params_give_the_current_url() {
        assert_eq!(urls().get("TPS2116DRLR"), Some("https://www.ti.com/lit/ds/symlink/tps2116.pdf"));
        assert_eq!(urls().get("OLD1"), None);
        assert!(Urls::default().add_params("{}").is_err());
    }

    #[test]
    fn links_become_urls_or_nothing() {
        let text = lib(&[
            ("HAS", "mx3:${Mpn1} ${Mpn2}", "TPS2116DRLR"),
            ("NONE", "MX3:${Mpn1}", "NONE1"),
            ("NOMPN", "mx3:${Mpn1}", ""),
            ("VENDOR", "https://example.com/ds.pdf", "TPS2116DRLR"),
            ("EMPTY", "", "TPS2116DRLR"),
        ]);
        assert_eq!(mpns(&text).unwrap(), ["TPS2116DRLR", "NONE1"]);
        let (edits, changes) = run(&text, &urls()).unwrap();
        let got: Vec<(&str, &str)> = changes.iter().map(|c| (c.symbol.as_str(), c.new.as_str())).collect();
        assert_eq!(got, [("HAS", "https://www.ti.com/lit/ds/symlink/tps2116.pdf"), ("NONE", ""), ("NOMPN", "")]);
        let new = apply_edits(&text, &edits);
        assert!(new.contains("(property \"Datasheet\" \"https://www.ti.com/lit/ds/symlink/tps2116.pdf\"\n"));
        assert!(new.contains("(property \"Datasheet\" \"https://example.com/ds.pdf\"\n"));
        assert!(!new.contains("mx3:"), "{new}");
        assert_eq!(new.lines().count(), text.lines().count());
        assert!(run(&new, &urls()).unwrap().0.is_empty(), "a second run changes it again");
    }

    #[test]
    fn schematics_rewrite_placed_symbols_and_their_copies() {
        let sch = format!(
            "(kicad_sch\n\t(version 20250114)\n\t(lib_symbols\n\t(symbol \"VHRD_X:TPS2116\"\n{}\t)\n\t)\n\t(symbol\n\t\t(lib_id \"VHRD_X:TPS2116\")\n{}\t)\n)\n",
            prop("Datasheet", "mx3:${Mpn1}") + &prop("Mpn1", "TPS2116DRLR"),
            prop("Reference", "U1") + &prop("Datasheet", "mx3:${Mpn1}") + &prop("Mpn1", "NONE1"),
        );
        let (edits, changes) = run(&sch, &urls()).unwrap();
        let got: Vec<(&str, &str)> = changes.iter().map(|c| (c.symbol.as_str(), c.mpn.as_str())).collect();
        assert_eq!(got, [("VHRD_X:TPS2116", "TPS2116DRLR"), ("U1", "NONE1")]);
        let new = apply_edits(&sch, &edits);
        assert!(!new.contains("mx3:"));
        assert!(run("(kicad_pcb)", &urls()).is_err());
    }
}
