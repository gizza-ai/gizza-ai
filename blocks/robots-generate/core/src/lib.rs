//! Builds a robots.txt (RFC 9309) from paths, crawler names and sitemap addresses.
//! Input with two possible meanings is refused, or the reading is named in the notes.

mod entry;
#[cfg(test)]
mod tests;

use entry::{crawler_names, delay, field_lines, gap_between, rule_paths, shown, sitemap_urls, split_directive};
use std::collections::HashSet;

/// Per text field.
pub const MAX_BYTES: usize = 50_000;
/// Lines, paths, crawlers or sitemaps per text field.
pub const MAX_ENTRIES: usize = 1000;
/// One path, crawler name or address, after encoding.
pub const MAX_PATH: usize = 2000;
pub const MAX_NAME: usize = 100;
pub const MAX_DELAY: u32 = 3600;
/// Google ignores what comes after 500 KiB; RFC 9309, 2.5 lets every crawler do so.
pub const MAX_FILE: usize = 500 * 1024;

#[derive(Default, Clone, Copy)]
pub struct Input<'a> {
    pub disallow: &'a str,
    pub allow: &'a str,
    pub sitemaps: &'a str,
    pub user_agent: &'a str,
    pub crawl_delay: &'a str,
    pub block_crawlers: &'a str,
    pub groups: &'a str,
}

#[derive(serde::Serialize, Debug, PartialEq)]
pub struct Robots {
    pub robots_txt: String,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Rule {
    pub allow: bool,
    pub path: String,
}

#[derive(Default)]
struct Group {
    agents: Vec<String>,
    rules: Vec<Rule>,
    delay: Option<u32>,
    /// An empty "Disallow:" was written: everything is allowed on purpose.
    open: bool,
}

impl Group {
    fn is_for_all(&self) -> bool {
        self.agents.iter().any(|a| a == "*")
    }

    fn paths(&self, allow: bool) -> impl Iterator<Item = &str> {
        self.rules.iter().filter(move |r| r.allow == allow).map(|r| r.path.as_str())
    }

    /// "/", "/*" and "/*$" are the same rule.
    fn has_whole_site(&self, allow: bool) -> bool {
        self.paths(allow).any(|p| same_as(p) == "/")
    }

    fn write(&self, out: &mut String) {
        for agent in &self.agents {
            out.push_str(&format!("User-agent: {agent}\n"));
        }
        for rule in &self.rules {
            out.push_str(&format!("{}: {}\n", if rule.allow { "Allow" } else { "Disallow" }, rule.path));
        }
        // Without any rule the next User-agent line would join this group.
        if self.rules.is_empty() {
            out.push_str("Disallow:\n");
        }
        if let Some(seconds) = self.delay {
            out.push_str(&format!("Crawl-delay: {seconds}\n"));
        }
    }
}

/// What the readers in entry.rs did, by kind, so that a kind gives one note.
#[derive(Default)]
pub(crate) struct Seen {
    pub slash: Vec<String>,
    pub encoded: Vec<String>,
    pub accents: Vec<String>,
    pub split: Vec<String>,
    pub stars: Vec<String>,
    pub dollars: Vec<String>,
    pub dots: Vec<String>,
    pub versions: Vec<String>,
    pub odd_names: Vec<String>,
    pub repeated: Vec<String>,
    pub comments: usize,
    /// Host of the full addresses among the rules.
    pub host: Option<String>,
}

/// The pattern without a trailing "*", which changes nothing (RFC 9309 matches prefixes).
fn same_as(path: &str) -> &str {
    let short = path.strip_suffix("*$").unwrap_or(path).trim_end_matches('*');
    // In "/a$*" the $ is an ordinary character; without the * it would be the end.
    if short.len() < path.len() && short.ends_with('$') { path } else { short }
}

/// Whether a rule matches an address (RFC 9309: from the start, * for anything, $ for the end).
fn matches(rule: &str, address: &str) -> bool {
    let (rule, to_end) = rule.strip_suffix('$').map_or((rule, false), |r| (r, true));
    let mut parts = rule.split('*');
    let Some(mut rest) = address.strip_prefix(parts.next().unwrap_or("")) else { return false };
    let mut last = None;
    for part in parts {
        if let Some(before) = last.replace(part) {
            match rest.find(before) {
                Some(i) => rest = &rest[i + before.len()..],
                None => return false,
            }
        }
    }
    match last {
        None => !to_end || rest.is_empty(),
        Some(part) if to_end => rest.ends_with(part),
        Some(part) => rest.contains(part),
    }
}

/// Above this many comparisons only equal rules are found, to keep huge files fast.
const MAX_COMPARED: usize = 2_000_000;

/// Whether the group's own rules block everything that `path` blocks: the longest rule
/// that matches it decides, and Allow wins a tie.
fn is_covered(group: &Group, path: &str) -> bool {
    let longest = |allow| group.paths(allow).filter(|r| matches(r, path)).map(str::len).max();
    longest(false).is_some_and(|blocked| longest(true).is_none_or(|open| blocked > open))
}

/// At most five examples.
fn list<T: AsRef<str>>(items: &[T]) -> String {
    let mut text = items.iter().take(5).map(AsRef::as_ref).collect::<Vec<_>>().join(", ");
    if items.len() > 5 {
        text.push_str(&format!(" and {} more", items.len() - 5));
    }
    text
}

fn dedupe(items: Vec<String>, key: impl Fn(&str) -> String, repeated: &mut Vec<String>) -> Vec<String> {
    let mut known = HashSet::new();
    items
        .into_iter()
        .filter(|i| {
            let new = known.insert(key(i));
            if !new {
                repeated.push(shown(i));
            }
            new
        })
        .collect()
}

fn who(group: &Group) -> String {
    if group.is_for_all() { "all crawlers (*)".into() } else { list(&group.agents.iter().map(|a| shown(a)).collect::<Vec<_>>()) }
}

/// Reads one text field of rules, one path per line.
fn read_rules(text: &str, name: &str, allow: bool, seen: &mut Seen) -> Result<Vec<Rule>, String> {
    let mut paths = Vec::new();
    for (n, line) in field_lines(text, name, seen)? {
        paths.extend(rule_paths(line, allow, &format!("{name}, line {n}"), seen)?);
        if paths.len() > MAX_ENTRIES {
            return Err(format!("{name}: at most {MAX_ENTRIES} paths. Shorter paths or * can cover many addresses with one rule."));
        }
    }
    Ok(paths.into_iter().map(|path| Rule { allow, path }).collect())
}

fn read_names(text: &str, name: &str, seen: &mut Seen) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    for (n, line) in field_lines(text, name, seen)? {
        names.extend(crawler_names(line, &format!("{name}, line {n}"), seen)?);
        if names.len() > MAX_ENTRIES {
            return Err(format!("{name}: at most {MAX_ENTRIES} crawlers."));
        }
    }
    Ok(dedupe(names, str::to_ascii_lowercase, &mut seen.repeated))
}

/// Groups written as in a robots.txt. Sitemap lines go to `sitemaps`.
fn read_groups(text: &str, seen: &mut Seen, sitemaps: &mut Vec<String>) -> Result<Vec<Group>, String> {
    const HOW: &str = "Write groups as in a robots.txt, for example \"User-agent: Googlebot\" and on the next line \"Disallow: /drafts/\".";
    let mut groups: Vec<Group> = Vec::new();
    // No Allow or Disallow line since the last User-agent line.
    let mut naming = false;
    let mut last_name = 0;
    let mut has_delay = false;
    let mut rules = 0;
    for (n, line) in field_lines(text, "groups", seen)? {
        let at = format!("groups, line {n}");
        let (key, value) = split_directive(line).ok_or_else(|| format!("{at}: {} is not a robots.txt line. {HOW}", shown(line)))?;
        if key == "sitemap" {
            sitemaps.extend(sitemap_urls(value, &at)?);
            continue;
        }
        if key == "user-agent" {
            if value.is_empty() {
                return Err(format!("{at}: a crawler name is missing after User-agent:, such as Googlebot, or * for all."));
            }
            let names = crawler_names(value, &at, seen)?;
            if naming && (has_delay || gap_between(text, last_name, n)) {
                let before = groups.last().map(who).unwrap_or_default();
                return Err(format!("{at}: {before} has no Allow or Disallow line above this User-agent line, so crawlers would give both the same rules. If you want that, put the User-agent lines directly below each other. If {before} may visit everything, add the line \"Disallow:\" to its group."));
            }
            if !naming {
                groups.push(Group::default());
                has_delay = false;
            }
            if let Some(group) = groups.last_mut() {
                group.agents.extend(names);
                if group.agents.len() > MAX_ENTRIES {
                    return Err(format!("{at}: at most {MAX_ENTRIES} crawlers per group."));
                }
            }
            naming = true;
            last_name = n;
            continue;
        }
        if !matches!(key.as_str(), "allow" | "disallow" | "crawl-delay") {
            return Err(match key.as_str() {
                "noindex" | "nofollow" => format!("{at}: {key} does not work in robots.txt. Use a robots meta tag or the X-Robots-Tag header on the pages, and do not block those pages here, or crawlers will not see it."),
                "clean-param" | "host" | "request-rate" | "visit-time" | "content-signal" => format!("{at}: {key} is not part of the robots.txt standard and is not supported here. Remove the line, and add it to the finished file yourself if you need it."),
                _ => format!("{at}: {} is not a known field. Use User-agent, Disallow, Allow, Crawl-delay or Sitemap. {HOW}", shown(&key)),
            });
        }
        let Some(group) = groups.last_mut() else {
            return Err(format!("{at}: crawlers ignore rules above the first User-agent line. Add one before it, such as \"User-agent: Googlebot\"."));
        };
        match key.as_str() {
            "crawl-delay" => {
                if group.delay.is_some() {
                    return Err(format!("{at}: this group already has a Crawl-delay. Keep one."));
                }
                group.delay = Some(delay(value, &at)?.ok_or_else(|| format!("{at}: remove the Crawl-delay line if there should be no delay."))?);
                has_delay = true;
            }
            _ => {
                let allow = key == "allow";
                naming = false;
                let paths = rule_paths(value, allow, &at, seen)?;
                if paths.is_empty() {
                    if allow {
                        return Err(format!("{at}: write a path after Allow:, such as /, or remove the line."));
                    }
                    group.open = true;
                }
                rules += paths.len();
                if rules > MAX_ENTRIES {
                    return Err(format!("groups: at most {MAX_ENTRIES} paths."));
                }
                group.rules.extend(paths.into_iter().map(|path| Rule { allow, path }));
            }
        }
    }
    for group in &mut groups {
        group.agents = dedupe(std::mem::take(&mut group.agents), str::to_ascii_lowercase, &mut seen.repeated);
    }
    Ok(groups)
}

/// Removes repeated rules; refuses a path that is both allowed and disallowed.
fn tidy(group: &mut Group, seen: &mut Seen) -> Result<(), String> {
    let mut known: HashSet<(bool, String)> = HashSet::new();
    let mut kept = Vec::with_capacity(group.rules.len());
    for rule in std::mem::take(&mut group.rules) {
        let same = same_as(&rule.path).to_string();
        if known.contains(&(!rule.allow, same.clone())) {
            return Err(format!("{} is both allowed and disallowed for {}. Crawlers would allow it. Remove it from one of the two.", shown(&rule.path), who(group)));
        }
        if known.insert((rule.allow, same)) {
            kept.push(rule);
        } else {
            seen.repeated.push(shown(&rule.path));
        }
    }
    group.rules = kept;
    Ok(())
}

pub fn generate(input: &Input) -> Result<Robots, String> {
    let mut seen = Seen::default();
    let mut agents = read_names(input.user_agent, "user_agent", &mut seen)?;
    if agents.is_empty() {
        agents.push("*".into());
    }
    let disallow = read_rules(input.disallow, "disallow", false, &mut seen)?;
    let allow = read_rules(input.allow, "allow", true, &mut seen)?;
    let blocked = read_names(input.block_crawlers, "block_crawlers", &mut seen)?;
    if blocked.iter().any(|b| b == "*") {
        return Err("block_crawlers: this field takes names, such as GPTBot. To block all crawlers, enter / in disallow and leave user_agent at *.".into());
    }
    let mut sitemaps = Vec::new();
    for (n, line) in field_lines(input.sitemaps, "sitemaps", &mut seen)? {
        let line = match split_directive(line) {
            Some((key, value)) if key == "sitemap" => value,
            _ => line,
        };
        sitemaps.extend(sitemap_urls(line, &format!("sitemaps, line {n}"))?);
    }
    let groups = read_groups(input.groups, &mut seen, &mut sitemaps)?;
    if sitemaps.len() > MAX_ENTRIES {
        return Err(format!("sitemaps: at most {MAX_ENTRIES}. A sitemap index file can list up to 50,000 sitemaps in one address."));
    }
    let sitemaps = dedupe(sitemaps, str::to_string, &mut seen.repeated);

    // Older crawlers take the first rule that matches, not the longest: exceptions go first.
    let (exceptions, wide): (Vec<Rule>, Vec<Rule>) =
        allow.into_iter().partition(|a| !disallow.iter().any(|d| d.path != a.path && d.path.starts_with(same_as(&a.path))));
    let mut main = Group { agents, delay: delay(input.crawl_delay, "crawl_delay")?, ..Group::default() };
    main.rules = [exceptions, disallow, wide].concat();

    let nothing_for_all = main.rules.is_empty() && main.delay.is_none() && main.agents == ["*"];
    let mut all = Vec::new();
    if !nothing_for_all || (groups.is_empty() && blocked.is_empty()) {
        all.push(main);
    }
    all.extend(groups);
    if !blocked.is_empty() {
        all.push(Group { agents: blocked, rules: vec![Rule { allow: false, path: "/".into() }], ..Group::default() });
    }

    let mut named = HashSet::new();
    for group in &mut all {
        for agent in &group.agents {
            if !named.insert(agent.to_ascii_lowercase()) {
                return Err(format!("{} is in two groups (user_agent, groups and block_crawlers each make groups). Put all rules for one crawler in one group.", if agent == "*" { "* (all crawlers)" } else { agent }));
            }
        }
        tidy(group, &mut seen)?;
    }

    let mut text = String::new();
    for group in &all {
        if !text.is_empty() {
            text.push('\n');
        }
        group.write(&mut text);
    }
    if !sitemaps.is_empty() {
        text.push('\n');
        for url in &sitemaps {
            text.push_str(&format!("Sitemap: {url}\n"));
        }
    }
    if text.len() > MAX_FILE {
        return Err(format!("The file would have {} bytes. Crawlers may ignore everything after {MAX_FILE} bytes (500 KiB), so use fewer or shorter rules.", text.len()));
    }
    let notes = notes(&all, &seen);
    Ok(Robots { robots_txt: text, notes })
}

fn notes(groups: &[Group], seen: &Seen) -> Vec<String> {
    let mut notes = Vec::new();
    // What the file does.
    let nothing_blocked = groups.iter().all(|g| g.paths(false).next().is_none());
    if nothing_blocked {
        notes.push("Nothing is blocked: every crawler may visit the whole site, the same as without a robots.txt.".into());
    }
    let for_all = groups.iter().find(|g| g.is_for_all());
    if let Some(group) = for_all.filter(|g| g.has_whole_site(false)) {
        if group.paths(true).next().is_none() {
            notes.push("Disallow: / blocks the whole site for all crawlers without a group of their own, search engines included. For the home page only, use /$.".into());
        } else if !group.paths(true).any(|p| p == "/$") {
            notes.push("Disallow: / blocks everything except the allowed paths, for all crawlers without a group of their own. The home page is blocked too; add /$ to the allowed paths to open it.".into());
        }
        if !groups.iter().flat_map(|g| &g.agents).any(|a| a.to_ascii_lowercase().starts_with("adsbot-google")) {
            notes.push("Google's ad checkers (AdsBot-Google, AdsBot-Google-Mobile) ignore rules for *. Name them if they should be blocked too.".into());
        }
    }
    for group in groups {
        if group.paths(false).next().is_none() && group.paths(true).any(|p| same_as(p) != "/") {
            notes.push(format!("The Allow rules for {} change nothing, because everything that is not disallowed is allowed. If only these paths should be visited, also disallow /.", who(group)));
        }
        if !nothing_blocked && group.rules.is_empty() && !group.open && !group.is_for_all() {
            notes.push(format!("{} has no rules, so it may visit everything (\"Disallow:\" with nothing after it).", who(group)));
        }
    }
    if let Some(star) = for_all {
        let general: Vec<&str> = star.paths(false).collect();
        // Crawlers with the same open paths share a sentence.
        let mut open: Vec<(Vec<&String>, Vec<&str>)> = Vec::new();
        let mut compared = 0_usize;
        for group in groups.iter().filter(|g| !g.is_for_all() && !g.has_whole_site(false) && !g.has_whole_site(true) && !g.open) {
            let own: HashSet<&str> = group.paths(false).map(same_as).collect();
            compared = compared.saturating_add(general.len().saturating_mul(group.rules.len()));
            let compare = compared <= MAX_COMPARED;
            let lacks: Vec<&str> = general.iter().copied().filter(|p| !own.contains(same_as(p)) && !(compare && is_covered(group, p))).collect();
            if lacks.is_empty() {
                continue;
            }
            match open.last_mut().filter(|(_, paths)| *paths == lacks) {
                Some((agents, _)) => agents.extend(&group.agents),
                None => open.push((group.agents.iter().collect(), lacks)),
            }
        }
        if !open.is_empty() {
            let mut text = "A crawler with its own group ignores the rules for *.".to_string();
            for (agents, paths) in open.iter().take(5) {
                text += &format!(" Not blocked for {}: {}.", list(agents), list(&paths.iter().map(|p| shown(p)).collect::<Vec<_>>()));
            }
            if open.len() > 5 {
                text += " The same goes for other crawlers with a group.";
            }
            notes.push(text + " Repeat these rules in its group if they should count there too.");
        }
    }
    let mut prefixes: Vec<&str> = Vec::new();
    for path in groups.iter().flat_map(|g| g.paths(false)) {
        let last = path.rsplit('/').next().unwrap_or("");
        let plain = !last.is_empty() && last.chars().all(|c| c.is_ascii_alphanumeric() || "-_%".contains(c));
        if plain && !prefixes.contains(&path) {
            prefixes.push(path);
        }
    }
    if let Some(p) = prefixes.first() {
        let p = shown(p);
        let unless = if groups.iter().any(|g| g.paths(true).next().is_some()) { ", unless an allowed path opens them" } else { "" };
        notes.push(format!("A rule covers every address that starts with it: {p} also blocks {p}.html and {p}-2{unless}. To block only the folder, end it with a slash.{}", if prefixes.len() > 1 { format!(" This applies to {}.", list(&prefixes.iter().map(|p| shown(p)).collect::<Vec<_>>())) } else { String::new() }));
    }
    if let Some(slowest) = groups.iter().filter_map(|g| g.delay).max() {
        let limit = if slowest >= 60 { format!(" {slowest} seconds allow at most {} pages a day.", 86_400 / slowest) } else { String::new() };
        notes.push(format!("Crawl-delay is not part of the standard: Google ignores it, some other crawlers follow it.{limit}"));
    }
    // How the input was read.
    let mut say = |items: &[String], text: &str| {
        if !items.is_empty() {
            notes.push(format!("{text}: {}.", list(items)));
        }
    };
    say(&seen.slash, "Paths start at the root of the site, so a slash was added (for any depth write /*/ before the name)");
    say(&seen.split, "Read as several paths, separated by commas");
    say(&seen.encoded, "Written with percent-encoding, as crawlers compare it");
    say(&seen.accents, "Contains an accent stored as a separate character, which gives another address than the usual é or ü. Compare with the address in your browser");
    say(&seen.stars, "Several * in a row mean the same as one, so they were shortened");
    say(&seen.dollars, "$ marks the end of an address only as the last character. Elsewhere it is an ordinary character for Google, and other crawlers may differ");
    say(&seen.dots, "This matches only names that start with a dot. Rules are not regular expressions; for everything in the folder leave out .*");
    say(&seen.versions, "The version was left out, because crawlers look for the name only");
    say(&seen.odd_names, "The standard allows only letters, - and _ in crawler names. Use this one only if the crawler's own documentation gives it");
    say(&seen.repeated, "Entered twice, written once");
    if seen.comments > 0 {
        notes.push("Comments (#) were left out.".into());
    }
    if let Some(host) = &seen.host {
        notes.push(format!("Only the path of full addresses is used. These rules are for {host} alone; each subdomain needs its own robots.txt."));
    }
    notes
}
