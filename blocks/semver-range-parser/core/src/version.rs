//! Versions as semver.org 2.0.0 defines them, with the limits of each dialect.
use crate::Dialect;
use std::cmp::Ordering;

/// Number.MAX_SAFE_INTEGER: node-semver rejects larger version numbers.
pub const NPM_MAX_NUMBER: u64 = 9_007_199_254_740_991;
/// node-semver rejects longer versions.
pub const NPM_MAX_VERSION: usize = 256;

#[derive(Clone, Debug)]
pub enum Ident {
    /// The digits as written, and the digits to compare by.
    Number { text: String, key: String },
    Text(String),
}

impl Ident {
    fn new(text: &str, dialect: Dialect) -> Ident {
        if !text.bytes().all(|b| b.is_ascii_digit()) {
            return Ident::Text(text.to_string());
        }
        // node-semver compares these numbers as floating point, so large ones are rounded.
        let key = match (dialect, text.parse::<u64>()) {
            (Dialect::Npm, Ok(n)) if n <= NPM_MAX_NUMBER => text.to_string(),
            (Dialect::Npm, _) => format!("{:.0}", text.parse::<f64>().unwrap_or(f64::MAX)),
            _ => text.to_string(),
        };
        Ident::Number { text: text.to_string(), key }
    }

    pub fn is_rounded(&self) -> bool {
        matches!(self, Ident::Number { text, key } if text != key)
    }

    fn text(&self) -> &str {
        match self {
            Ident::Number { text, .. } | Ident::Text(text) => text,
        }
    }
}

/// semver.org 2.0.0, section 11.4: numbers by value, text in ASCII order, numbers first.
impl Ord for Ident {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Ident::Number { key: a, .. }, Ident::Number { key: b, .. }) => a.len().cmp(&b.len()).then_with(|| a.cmp(b)),
            (Ident::Number { .. }, Ident::Text(_)) => Ordering::Less,
            (Ident::Text(_), Ident::Number { .. }) => Ordering::Greater,
            (Ident::Text(a), Ident::Text(b)) => a.cmp(b),
        }
    }
}

impl PartialEq for Ident {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Ident {}

impl PartialOrd for Ident {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// A version without its build metadata, which has no influence on the order.
#[derive(Clone, Debug)]
pub struct Version {
    pub numbers: [u64; 3],
    pub pre: Vec<Ident>,
}

impl Version {
    pub fn release(numbers: [u64; 3]) -> Version {
        Version { numbers, pre: Vec::new() }
    }

    /// The lowest prerelease of these numbers, such as 2.0.0-0.
    pub fn first_prerelease(numbers: [u64; 3]) -> Version {
        Version { numbers, pre: vec![Ident::new("0", Dialect::Cargo)] }
    }

    pub fn with_pre(numbers: [u64; 3], pre: &str, dialect: Dialect) -> Version {
        let pre = if pre.is_empty() { Vec::new() } else { pre.split('.').map(|i| Ident::new(i, dialect)).collect() };
        Version { numbers, pre }
    }

    pub fn is_prerelease(&self) -> bool {
        !self.pre.is_empty()
    }

    /// The next prerelease after this one: nothing fits between 1.0.0-a and 1.0.0-a.0.
    pub fn next_prerelease(&self) -> Version {
        let mut next = self.clone();
        next.pre.push(Ident::new("0", Dialect::Cargo));
        next
    }

    /// The numbers of the next release, if the dialect can write them.
    pub fn next_numbers(&self, dialect: Dialect) -> Option<[u64; 3]> {
        let max = dialect.max_number();
        let [major, minor, patch] = self.numbers;
        if patch < max {
            Some([major, minor, patch + 1])
        } else if minor < max {
            Some([major, minor + 1, 0])
        } else if major < max {
            Some([major + 1, 0, 0])
        } else {
            None
        }
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let [major, minor, patch] = self.numbers;
        write!(f, "{major}.{minor}.{patch}")?;
        for (i, ident) in self.pre.iter().enumerate() {
            write!(f, "{}{}", if i == 0 { '-' } else { '.' }, ident.text())?;
        }
        Ok(())
    }
}

impl PartialEq for Version {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Version {}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Precedence: semver.org 2.0.0, section 11.
impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        let pre = || match (self.pre.is_empty(), other.pre.is_empty()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) => self.pre.cmp(&other.pre),
        };
        self.numbers.cmp(&other.numbers).then_with(pre)
    }
}

/// Dot-separated identifiers of letters, digits and hyphens. Without `zeros`, numbers with a
/// leading zero are not valid.
pub fn valid_identifiers(text: &str, zeros: bool) -> bool {
    text.split('.').all(|id| {
        let digits = id.bytes().all(|b| b.is_ascii_digit());
        !id.is_empty()
            && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            && (zeros || !digits || id.len() == 1 || !id.starts_with('0'))
    })
}

pub fn valid_number(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) && (text.len() == 1 || !text.starts_with('0'))
}

/// A version as the strict parser of the dialect reads it: three numbers, then optionally
/// -prerelease and +build. The error is a reason that fits after "1.2: ".
pub fn parse_version(text: &str, dialect: Dialect) -> Result<Version, String> {
    let body = match dialect {
        Dialect::Npm => text.strip_prefix('v').unwrap_or(text),
        Dialect::Cargo => text,
    };
    let (rest, build) = body.split_once('+').map_or((body, None), |(r, b)| (r, Some(b)));
    let (main, pre) = rest.split_once('-').map_or((rest, None), |(m, p)| (m, Some(p)));
    let parts: Vec<&str> = main.split('.').collect();
    let good = parts.len() == 3
        && parts.iter().all(|p| valid_number(p))
        && pre.map_or(true, |p| valid_identifiers(p, false))
        && build.map_or(true, |b| valid_identifiers(b, true));
    if !good {
        return Err(why_not_a_version(text, &parts, pre, build, dialect));
    }
    if dialect == Dialect::Npm && text.len() > NPM_MAX_VERSION {
        return Err(format!("longer than {NPM_MAX_VERSION} characters, which npm does not accept"));
    }
    let mut numbers = [0; 3];
    for (number, part) in numbers.iter_mut().zip(&parts) {
        *number = part.parse().ok().filter(|n| *n <= dialect.max_number()).ok_or_else(|| too_large(dialect))?;
    }
    Ok(Version::with_pre(numbers, pre.unwrap_or(""), dialect))
}

pub fn too_large(dialect: Dialect) -> String {
    format!("a number in it is too large; the largest for {} is {}", dialect.name(), dialect.max_number())
}

fn why_not_a_version(text: &str, parts: &[&str], pre: Option<&str>, build: Option<&str>, dialect: Dialect) -> String {
    let numeric = |p: &&str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    let rest = &text[text.find(|c: char| !matches!(c, 'v' | 'V' | '=')).unwrap_or(text.len())..];
    if rest.len() < text.len() && parse_version(rest, dialect).is_ok() {
        return format!("{} does not accept the \"{}\" in front; write {rest}", dialect.name(), &text[..text.len() - rest.len()]);
    }
    if text.starts_with(['^', '~', '<', '>', '=']) || parts.iter().any(|p| matches!(*p, "x" | "X" | "*")) {
        return "this is a range, not a version".to_string();
    }
    if let Some((_, version)) = text.rsplit_once('@').filter(|(_, v)| parse_version(v, dialect).is_ok()) {
        return format!("write only the version, {version}");
    }
    if parts.iter().all(numeric) {
        if parts.iter().any(|p| !valid_number(p)) {
            return "numbers cannot have leading zeros".to_string();
        }
        if parts.len() < 3 {
            let zeros = ".0".repeat(3 - parts.len());
            return format!("a version needs three numbers, such as {}{zeros}", parts.join("."));
        }
        if parts.len() > 3 {
            return format!("a version has three numbers, not {}", parts.len());
        }
        if let Some(pre) = pre.filter(|p| !valid_identifiers(p, false)) {
            return if valid_identifiers(pre, true) {
                "numbers in the prerelease cannot have leading zeros".to_string()
            } else {
                "the prerelease after - can have only letters, digits and hyphens, separated by dots".to_string()
            };
        }
        if build.is_some() {
            return "the build metadata after + can have only letters, digits and hyphens, separated by dots".to_string();
        }
    }
    "not a version; expected three numbers, such as 1.2.3 or 1.2.3-beta.1".to_string()
}
