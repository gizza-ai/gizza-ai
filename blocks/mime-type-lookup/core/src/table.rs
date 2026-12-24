//! The built-in tables. Sources: data/README.md.
use std::collections::BTreeMap;
use std::sync::LazyLock;

pub struct TypeRow {
    pub status: &'static str,
    /// The usual extension first.
    pub extensions: Vec<&'static str>,
    /// Set when this is another name for a more usual type.
    pub usual: Option<&'static str>,
    pub name: Option<&'static str>,
    pub note: Option<&'static str>,
}

pub struct ExtensionRow {
    /// The best one first; never empty.
    pub types: Vec<&'static str>,
    pub note: Option<&'static str>,
}

fn some(s: &'static str) -> Option<&'static str> {
    (!s.is_empty()).then_some(s)
}

pub static TYPES: LazyLock<BTreeMap<&'static str, TypeRow>> = LazyLock::new(|| {
    let mut types: BTreeMap<_, _> = include_str!("data/types.tsv")
        .lines()
        .map(|line| {
            let mut f = line.split('\t');
            let mut next = || f.next().unwrap_or_default();
            let name = next();
            let status = match next() {
                "r" => "registered",
                "d" => "obsolete",
                _ => "unregistered",
            };
            (name, TypeRow { status, extensions: next().split_whitespace().collect(), usual: some(next()), name: some(next()), note: None })
        })
        .collect();
    for (name, note) in include_str!("data/type_notes.tsv").lines().filter_map(|l| l.split_once('\t')) {
        if let Some(row) = types.get_mut(name) {
            row.note = Some(note);
        }
    }
    types
});

pub static EXTENSIONS: LazyLock<BTreeMap<&'static str, ExtensionRow>> = LazyLock::new(|| {
    include_str!("data/extensions.tsv")
        .lines()
        .map(|line| {
            let mut f = line.split('\t');
            let mut next = || f.next().unwrap_or_default();
            (next(), ExtensionRow { types: next().split_whitespace().collect(), note: some(next()) })
        })
        .collect()
});
