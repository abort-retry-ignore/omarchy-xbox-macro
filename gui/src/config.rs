//! Reads and edits `~/.config/hd2-macro/config.toml` without disturbing
//! anything the GUI does not own: comments, ordering and every other table
//! survive a save. Only the ten digit entries under `[hotkeys]` are touched.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use toml_edit::{DocumentMut, Item, Table, Value};

/// Slot `n` is the keyboard key `n`, i.e. the `n = "..."` entry in `[hotkeys]`.
pub const SLOTS: usize = 10;

pub type Bindings = [Option<String>; SLOTS];

/// What can be assigned to a key, read from the config itself so the menu
/// always matches the user's own `[stratagems]` and `[macros.*]` tables.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Catalog {
    /// (name, code such as "DURRU"), in file order.
    pub stratagems: Vec<(String, String)>,
    pub macros: Vec<String>,
}

/// Targets the daemon understands that are not stratagems or macros.
pub const SPECIAL: [(&str, &str); 3] = [
    ("toggle", "arm / disarm the macros"),
    ("panic", "release every button now"),
    ("wake", "nudge the pad so the browser sees it"),
];

pub fn config_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"));
    base.join("hd2-macro").join("config.toml")
}

pub fn parse(text: &str) -> Result<DocumentMut, String> {
    text.parse::<DocumentMut>().map_err(|e| e.to_string())
}

pub fn catalog(doc: &DocumentMut) -> Catalog {
    let mut out = Catalog::default();
    if let Some(t) = doc.get("stratagems").and_then(Item::as_table_like) {
        for (name, item) in t.iter() {
            if let Some(code) = item.as_str() {
                out.stratagems.push((name.to_string(), code.to_string()));
            }
        }
    }
    if let Some(t) = doc.get("macros").and_then(Item::as_table_like) {
        out.macros = t.iter().map(|(name, _)| name.to_string()).collect();
    }
    out
}

pub fn bindings(doc: &DocumentMut) -> Bindings {
    let mut out: Bindings = Default::default();
    if let Some(t) = doc.get("hotkeys").and_then(Item::as_table_like) {
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = t
                .get(&i.to_string())
                .and_then(Item::as_str)
                .map(str::to_string);
        }
    }
    out
}

/// Writes `wanted` into `[hotkeys]`. Unchanged entries are left byte-for-byte
/// alone; changed ones keep their trailing comment; `None` removes the key.
pub fn apply(doc: &mut DocumentMut, wanted: &Bindings) {
    if !doc.contains_key("hotkeys") {
        doc["hotkeys"] = Item::Table(Table::new());
    }
    let Some(table) = doc["hotkeys"].as_table_like_mut() else {
        return;
    };
    for (i, want) in wanted.iter().enumerate() {
        let key = i.to_string();
        match want {
            None => {
                table.remove(&key);
            }
            Some(target) => {
                if let Some(old) = table.get_mut(&key).and_then(Item::as_value_mut) {
                    if old.as_str() != Some(target) {
                        let decor = old.decor().clone();
                        let mut new = Value::from(target.as_str());
                        *new.decor_mut() = decor;
                        *old = new;
                    }
                } else {
                    table.insert(&key, Item::Value(Value::from(target.as_str())));
                }
            }
        }
    }
}

/// Write via a temp file in the same directory and rename over the target, so
/// the daemon (which polls the mtime) never reads a half-written file.
pub fn write_atomic(path: &Path, text: &str) -> io::Result<()> {
    let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let tmp = real.with_extension("toml.hd2-gui.tmp");
    fs::write(&tmp, text)?;
    if let Ok(meta) = fs::metadata(&real) {
        let _ = fs::set_permissions(&tmp, meta.permissions());
    }
    fs::rename(&tmp, &real).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"# top comment
[hotkeys]
# the digit row
1 = "reinforce"   # keep me
2 = "resupply"
# 5 is unbound on purpose
6 = "machine_gun"
"ALT+SHIFT+M" = "toggle"

[stratagems]
reinforce = "UDRLU"
resupply  = "DDUR"
machine_gun_sentry = "DURRU"

[macros.dive_prone]
steps = ["press B 120"]
"#;

    fn doc() -> DocumentMut {
        parse(SAMPLE).unwrap()
    }

    #[test]
    fn reads_catalog_and_bindings() {
        let d = doc();
        let c = catalog(&d);
        assert_eq!(c.stratagems.len(), 3);
        assert_eq!(c.stratagems[2], ("machine_gun_sentry".into(), "DURRU".into()));
        assert_eq!(c.macros, vec!["dive_prone".to_string()]);
        let b = bindings(&d);
        assert_eq!(b[1].as_deref(), Some("reinforce"));
        assert_eq!(b[6].as_deref(), Some("machine_gun"));
        assert_eq!(b[0], None);
        assert_eq!(b[5], None);
    }

    #[test]
    fn unchanged_apply_is_byte_identical() {
        let mut d = doc();
        let b = bindings(&d);
        apply(&mut d, &b);
        assert_eq!(d.to_string(), SAMPLE);
    }

    #[test]
    fn edit_keeps_comments_and_other_keys() {
        let mut d = doc();
        let mut b = bindings(&d);
        b[1] = Some("resupply".into()); // change, has inline comment
        b[6] = Some("machine_gun_sentry".into());
        b[2] = None; // unbind
        b[0] = Some("macro:dive_prone".into()); // new
        apply(&mut d, &b);
        let out = d.to_string();
        assert!(out.contains("1 = \"resupply\"   # keep me"), "{out}");
        assert!(out.contains("6 = \"machine_gun_sentry\""));
        assert!(!out.contains("2 = "));
        assert!(out.contains("0 = \"macro:dive_prone\""));
        assert!(out.contains("# 5 is unbound on purpose"));
        assert!(out.contains("# top comment"));
        assert!(out.contains("\"ALT+SHIFT+M\" = \"toggle\""));
        assert!(out.contains("[macros.dive_prone]"));
        // Result is still valid TOML and reads back as requested.
        let back = bindings(&parse(&out).unwrap());
        assert_eq!(back, b);
    }

    #[test]
    fn creates_hotkeys_table_when_missing() {
        let mut d = parse("[stratagems]\na = \"UD\"\n").unwrap();
        let mut b: Bindings = Default::default();
        b[3] = Some("a".into());
        apply(&mut d, &b);
        assert_eq!(bindings(&parse(&d.to_string()).unwrap())[3].as_deref(), Some("a"));
    }

    #[test]
    fn atomic_write_replaces_content() {
        let dir = std::env::temp_dir().join(format!("hd2gui-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let p = dir.join("config.toml");
        fs::write(&p, "old").unwrap();
        write_atomic(&p, "new").unwrap();
        assert_eq!(fs::read_to_string(&p).unwrap(), "new");
        assert!(!dir.join("config.toml.hd2-gui.tmp").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
