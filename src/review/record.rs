//! The review record: for each module README, the hashes of the code it was
//! last reviewed against, and how a module's code differs from them.

use std::collections::BTreeMap;
use std::fmt;

/// The hash of each source file of one module, keyed by its path below the
/// source folder, such as `uart/tx.rs`.
pub type Hashes = BTreeMap<String, String>;

/// The first lines of the record file.
const HEADER: &str = "\
# Written by `archbook review`: the code each module's README was last
# reviewed against. A README whose code no longer matches is flagged until it
# has been reviewed again.
";

/// Every module's recorded hashes, keyed by module path, such as `link/frame`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Record {
    /// The hashes, by module path.
    modules: BTreeMap<String, Hashes>,
}

impl Record {
    /// Reads the text of a record file.
    pub fn parse(text: &str) -> Result<Self, String> {
        let table: toml::Table = text.parse().map_err(|e| format!("{e}"))?;
        let mut modules = BTreeMap::new();
        for (module, files) in table {
            let files = files
                .as_table()
                .ok_or_else(|| format!("`{module}` is not a table of file hashes"))?;
            let mut hashes = Hashes::new();
            for (file, hash) in files {
                let hash = hash
                    .as_str()
                    .ok_or_else(|| format!("`{module}.{file}` is not a hash"))?;
                hashes.insert(file.clone(), hash.to_owned());
            }
            modules.insert(module, hashes);
        }
        Ok(Self { modules })
    }

    /// The text of the record file.
    pub fn render(&self) -> String {
        let mut table = toml::Table::new();
        for (module, hashes) in &self.modules {
            let files: toml::Table = (hashes.iter())
                .map(|(file, hash)| (file.clone(), toml::Value::String(hash.clone())))
                .collect();
            table.insert(module.clone(), toml::Value::Table(files));
        }
        let body = toml::to_string(&table).expect("a table of strings always serializes");
        format!("{HEADER}\n{body}")
    }

    /// The hashes recorded for `module`.
    pub fn get(&self, module: &str) -> Option<&Hashes> {
        self.modules.get(module)
    }

    /// Records `hashes` as reviewed for `module`.
    pub fn set(&mut self, module: &str, hashes: Hashes) {
        self.modules.insert(module.to_owned(), hashes);
    }

    /// Forgets `module`.
    pub fn remove(&mut self, module: &str) {
        self.modules.remove(module);
    }

    /// The modules with a record.
    pub fn modules(&self) -> impl Iterator<Item = &String> {
        self.modules.keys()
    }
}

/// How one source file differs from its recorded hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    /// The file's path below the source folder, such as `uart/tx.rs`.
    pub file: String,
    /// What happened to it: `changed`, `added` or `removed`.
    pub what: &'static str,
}

impl fmt::Display for Difference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.file, self.what)
    }
}

/// How `current` differs from `recorded`, one entry per file: the changed and
/// added files by name, then the removed ones.
pub fn differences(recorded: &Hashes, current: &Hashes) -> Vec<Difference> {
    let mut out = Vec::new();
    let mut push = |file: &String, what| {
        out.push(Difference {
            file: file.clone(),
            what,
        })
    };
    for (file, hash) in current {
        match recorded.get(file) {
            Some(old) if old == hash => {}
            Some(_) => push(file, "changed"),
            None => push(file, "added"),
        }
    }
    for file in recorded.keys().filter(|f| !current.contains_key(*f)) {
        push(file, "removed");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{Hashes, Record, differences};

    /// Hashes from `(file, hash)` pairs.
    fn hashes(pairs: &[(&str, &str)]) -> Hashes {
        (pairs.iter())
            .map(|(f, h)| ((*f).to_owned(), (*h).to_owned()))
            .collect()
    }

    #[test]
    fn a_record_survives_a_round_trip() {
        let mut record = Record::default();
        record.set("link/frame", hashes(&[("link/frame/mod.rs", "ab")]));
        record.set(
            "uart",
            hashes(&[("uart/mod.rs", "cd"), ("uart/tx.rs", "ef")]),
        );
        let text = record.render();
        assert!(text.contains("[\"link/frame\"]"), "{text}");
        assert_eq!(Record::parse(&text).unwrap(), record);
    }

    #[test]
    fn differences_name_each_file() {
        let old = hashes(&[("a.rs", "1"), ("b.rs", "2"), ("c.rs", "3")]);
        let new = hashes(&[("a.rs", "1"), ("b.rs", "9"), ("d.rs", "4")]);
        let found: Vec<String> = (differences(&old, &new).iter())
            .map(ToString::to_string)
            .collect();
        assert_eq!(found, ["b.rs changed", "d.rs added", "c.rs removed"]);
        assert!(differences(&old, &old).is_empty());
    }
}
