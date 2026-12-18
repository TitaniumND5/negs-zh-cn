//! Validate the locale catalogs and generate compile-time message identifiers.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use crate::i18n_pattern::{Part, parts};

fn read(path: &Path) -> BTreeMap<String, String> {
    println!("cargo:rerun-if-changed={}", path.display());
    let data = std::fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let entries: Vec<[String; 2]> = serde_json::from_slice(&data).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let mut catalog = BTreeMap::new();
    for [key, value] in entries {
        assert!(key.starts_with(|c: char| c.is_ascii_uppercase()) && key.bytes().all(|c| c.is_ascii_alphanumeric()), "invalid message key {key:?}");
        assert!(!value.is_empty() && !value.contains('\0'), "invalid message value for {key}");
        assert!(catalog.insert(key.clone(), value).is_none(), "duplicate message key {key} in {}", path.display());
    }
    catalog
}

fn arguments<'a>(key: &str, pattern: &'a str) -> Vec<&'a str> {
    let mut names = Vec::new();
    for part in parts(pattern) {
        if let Part::Argument(name) = part.unwrap_or_else(|error| panic!("{key}: {error}")) {
            names.push(name);
        }
    }
    names.sort_unstable();
    names
}

pub fn compile(manifest: &Path, out: &Path) {
    println!("cargo:rerun-if-changed=i18n_build.rs");
    println!("cargo:rerun-if-changed=i18n_pattern.rs");
    let english = read(&manifest.join("locales/en.json"));
    let chinese = read(&manifest.join("locales/zh-CN.json"));
    for key in chinese.keys() {
        assert!(english.contains_key(key), "unrecognized zh-CN key {key}");
    }
    let mut source = "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Key {\n".to_owned();
    for key in english.keys() {
        writeln!(source, "    {key},").unwrap();
    }
    source.push_str("}\nimpl Key {\n    pub(super) const fn messages(self) -> (&'static str, Option<&'static str>) {\n        match self {\n");
    for (key, original) in english {
        let required = arguments(&key, &original);
        let translation = chinese.get(&key);
        if let Some(translation) = translation {
            assert_eq!(required, arguments(&key, translation), "placeholder mismatch for {key}");
        }
        writeln!(source, "            Self::{key} => ({original:?}, {translation:?}),").unwrap();
    }
    source.push_str("        }\n    }\n}\n");
    std::fs::write(out.join("i18n_catalog.rs"), source).expect("write Windows message catalog");
}
