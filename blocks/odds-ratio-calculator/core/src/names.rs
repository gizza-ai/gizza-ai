//! What the names of lines and columns mean: an outcome, a group, a total or a measure.
//! A name that is not known stays `Unknown`; the caller must not guess from it.

/// How clearly a name is an outcome and not a group.
pub const UNKNOWN: i8 = 0;
/// `X` and `No X` with an unknown X: an outcome (migraine) or an exposure (coffee).
pub const PAIR: i8 = 1;
/// Yes and no, positive and negative.
pub const ANSWER: i8 = 2;
/// Often the outcome, but infected people can also be a group.
pub const HEALTH: i8 = 3;
pub const FINAL: i8 = 4;
pub const EVENT: i8 = 5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role {
    Event,
    NonEvent,
    Total,
    /// A percentage, an average, a time: no count of people.
    Measure,
    Group,
    Unknown,
}

#[derive(Clone, Debug)]
pub struct Name {
    pub role: Role,
    pub level: i8,
    negated: bool,
    /// What is left without "no", "number of" and the like.
    core: String,
    set: Option<usize>,
    /// The number of something: "Number treated", "Total exposed".
    numbered: bool,
}

/// Words for the event and for its opposite. Within a set every event word fits every opposite.
const SETS: [(i8, &str, &str); 11] = [
    (EVENT, "event events outcome outcomes endpoint endpoints", ""),
    (FINAL, "case cases", ""),
    (FINAL, "died dead die perished killed death deaths deceased fatal fatality fatalities mortality", "survived survivor survivors survival surviving alive living lived"),
    (HEALTH, "disease diseased ill illness sick sickness", "healthy well"),
    (HEALTH, "infected infection infections", ""),
    (HEALTH, "affected", ""),
    (HEALTH, "success successes successful succeeded responder responders response responded cured recovered improved better passed pass win wins", "failure failures failed fail worse worsened unchanged loss losses"),
    (ANSWER, "yes", "no"),
    (ANSWER, "positive pos", "negative neg"),
    (ANSWER, "present", "absent"),
    (ANSWER, "true", "false"),
];
const HEALTHY: usize = 3;
const SUCCESS: usize = 6;
/// Usual outcomes that have only "no ..." as their opposite.
const OUTCOMES: &str = "relapse relapses relapsed recurrence recurrences recurred cancer cancers tumour tumours tumor tumors stroke strokes mi infarction infarctions heartattack heartattacks covid covid19 flu influenza malaria measles pneumonia sepsis injury injuries injured fracture fractures fractured pain headache headaches migraine nausea vomiting symptom symptoms symptomatic asymptomatic pregnant pregnancy pregnancies hospitalised hospitalized hospitalisation hospitalization admitted readmitted readmission complication complications reaction reactions adverse sideeffect sideeffects bleeding progression progressed remission seroconverted converted conversion conversions clicked bought purchased defect defects defective broken won lost quit dropout dropouts hit hits miss missed cure recovery improvement";
const GROUPS: &str = "group groups arm arms cohort exposed exposure unexposed treated untreated treatment treatments placebo sham intervention drug drugs medication medicine therapy vaccine vaccines vaccinated vaccination dose doses men women man woman male males female females boys girls smoker smokers nonsmoker nonsmokers smoking control controls reference comparator experimental standard high low ever never";
const TOTALS: &str = "total totals n number numbers num nr sum all overall size sample samplesize groupsize grouptotal rowtotal columntotal denominator population atrisk patient patients people person persons subject subjects participant participants individual individuals enrolled randomized randomised included analysed analyzed assessed evaluated recruited tested screened visitors sessions visits trials attempts games births observations";
/// Totals that are never the name of a group.
const STRICT_TOTALS: &str = "total totals n number sum size samplesize groupsize grouptotal rowtotal columntotal denominator atrisk";
const MEASURES: &str = "percent percentage percentages pct rate rates risk risks proportion proportions mean means average averages median sd se sem stdev deviation variance iqr range score scores ratio odds probability incidence prevalence age pvalue ci personyears persontime patientyears persondays patientdays";
const TIMES: &str = "year years month months week weeks day days hour hours minute minutes time";
const FILLERS: &str = "of the a an with had has have having who that did do does in were was is are and";

fn has(list: &str, word: &str) -> bool {
    !word.is_empty() && list.split(' ').any(|w| w == word)
}

fn known(word: &str) -> bool {
    has(OUTCOMES, word) || has(GROUPS, word) || SETS.iter().any(|s| has(s.1, word) || has(s.2, word))
}

/// Letters and digits only, lower case.
pub fn plain(name: &str) -> String {
    name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Lower case words. "No." and "no of" become "number", "at risk" becomes "atrisk".
fn words(name: &str) -> Vec<String> {
    let lower = name.to_lowercase();
    let mut out: Vec<String> = Vec::new();
    let mut rest = lower.as_str();
    while let Some(start) = rest.find(char::is_alphanumeric) {
        rest = &rest[start..];
        let end = rest.find(|c: char| !c.is_alphanumeric()).unwrap_or(rest.len());
        let (word, after) = rest.split_at(end);
        let more = after.chars().any(char::is_alphanumeric);
        let next = after.split(|c: char| !c.is_alphanumeric()).find(|w| !w.is_empty());
        if word == "no" && more && (after.starts_with('.') || next == Some("of")) {
            out.push("number".into());
        } else if word == "risk" && out.last().is_some_and(|w| w == "at") {
            out.pop();
            out.push("atrisk".into());
        } else if let Some(base) = ["non", "not", "un", "no"].iter().filter_map(|p| word.strip_prefix(p)).find(|b| known(b) && !known(word)) {
            out.extend(["not".into(), base.to_string()]);
        } else {
            out.push(word.to_string());
        }
        rest = after;
    }
    out
}

impl Name {
    pub fn new(name: &str) -> Self {
        let words = words(name);
        let any = |list: &str| words.iter().any(|w| has(list, w));
        let strict = any(STRICT_TOTALS);
        let mut negated = false;
        let mut answer = None;
        let mut core: Vec<&str> = Vec::new();
        for (i, w) in words.iter().enumerate() {
            let w = w.as_str();
            if let Some(set) = (7..SETS.len()).find(|s| has(SETS[*s].1, w) || has(SETS[*s].2, w)) {
                negated |= has(SETS[set].2, w);
                answer = Some(set);
            } else if has("non not without", w) || (w == "free" && i > 0) {
                negated = true;
            } else if !(has(TOTALS, w) || has(FILLERS, w) || (strict && has("group row column", w))) {
                core.push(w);
            }
        }
        let joined = core.concat();
        let time = !core.is_empty() && core.iter().all(|w| has(TIMES, w) || has("follow up", w));
        let out = |role, level, set| Name { role, level, negated, core: joined.clone(), set, numbered: any("number total n num nr") };
        if any(MEASURES) && !any("high low") || has(MEASURES, &joined) || time || (core == ["p"] || core == ["p", "value"]) {
            return out(Role::Measure, UNKNOWN, None);
        }
        if core.is_empty() {
            return match answer {
                Some(set) => out(if negated { Role::NonEvent } else { Role::Event }, ANSWER, Some(set)),
                None if !negated && any(TOTALS) => out(Role::Total, UNKNOWN, None),
                None => out(Role::Unknown, if negated { PAIR } else { UNKNOWN }, None),
            };
        }
        // "Infected group" and "healthy controls" are groups, "treatment failure" is an outcome.
        if any("group groups arm arms cohort control controls") {
            return out(Role::Group, UNKNOWN, None);
        }
        let side = |event: bool| if event != negated { Role::Event } else { Role::NonEvent };
        let all = || core.iter().copied().chain([joined.as_str()]);
        for (i, (level, events, opposite)) in SETS.iter().enumerate() {
            let (yes, no) = (all().any(|w| has(events, w)), all().any(|w| has(opposite, w)));
            if yes || no {
                return out(if yes && no { Role::Unknown } else { side(yes) }, *level, Some(i));
            }
        }
        if all().any(|w| has(OUTCOMES, w)) {
            return out(side(true), HEALTH, None);
        }
        if all().any(|w| has(GROUPS, w)) {
            return out(Role::Group, UNKNOWN, None);
        }
        let level = if answer.is_some() || negated { PAIR } else { UNKNOWN };
        out(if negated { Role::NonEvent } else { Role::Unknown }, level, answer)
    }

    /// Not for "Patients", which can be a group.
    pub fn is_strict_total(name: &str) -> bool {
        Name::new(name).role == Role::Total && words(name).iter().any(|w| has(STRICT_TOTALS, w))
    }

    /// "Number treated" next to a column of events is a total.
    pub fn number_of_people(&self) -> bool {
        self.numbered && !self.negated && has("treated exposed vaccinated", &self.core)
    }

    pub fn negated_group(&self) -> bool {
        self.role == Role::Group && self.negated
    }
}

/// `Relapsed` and `No relapse`. True if the second one has the "no".
fn negation(a: &Name, b: &Name, texts: [&str; 2]) -> Option<bool> {
    let [x, y] = texts.map(plain);
    let prefixed = |short: &str, long: &str| !short.is_empty() && ["un", "non", "in"].iter().any(|p| long.strip_prefix(p) == Some(short));
    if prefixed(&x, &y) || prefixed(&y, &x) {
        return Some(y.len() > x.len());
    }
    let same = a.core.chars().zip(b.core.chars()).take_while(|(p, q)| p == q).count();
    let (p, q) = (a.core.chars().count(), b.core.chars().count());
    let similar = p > 0 && (a.core == b.core || same >= 4 && same + 3 >= p.max(q));
    (similar && a.negated != b.negated).then_some(b.negated)
}

fn case_control(texts: [&str; 2]) -> Option<bool> {
    let [x, y] = texts.map(plain);
    let (case, control) = (|w: &str| has("case cases", w), |w: &str| has("control controls", w));
    if case(&x) && control(&y) { Some(true) } else if control(&x) && case(&y) { Some(false) } else { None }
}

/// Are these an event and its opposite? True if the event comes first.
pub fn event_first(texts: [&str; 2]) -> Option<bool> {
    if let Some(first) = case_control(texts) {
        return Some(first);
    }
    let (a, b) = (Name::new(texts[0]), Name::new(texts[1]));
    if [a.role, b.role].iter().any(|r| matches!(r, Role::Group | Role::Measure | Role::Total)) {
        return None;
    }
    if let Some(first) = negation(&a, &b, texts) {
        return Some(first);
    }
    let (event, other, first) = match (a.role, b.role) {
        (Role::Event, Role::NonEvent) => (&a, &b, true),
        (Role::NonEvent, Role::Event) => (&b, &a, false),
        _ => return None,
    };
    let healthy = other.set == Some(HEALTHY) && !other.negated && event.level == HEALTH && event.set != Some(SUCCESS);
    let general = event.set == Some(0) && other.level >= HEALTH;
    (event.set.is_some() && event.set == other.set && (event.core.is_empty() == other.core.is_empty()) || healthy || general).then_some(first)
}

/// How clearly the names of two lines or columns are outcomes. Below 0: they are groups.
pub fn outcome_level(texts: [&str; 2]) -> i8 {
    if case_control(texts).is_some() {
        return UNKNOWN;
    }
    if yes_no_letters(texts) {
        return ANSWER;
    }
    if texts.iter().any(|t| Name::is_strict_total(t)) {
        return EVENT;
    }
    let names = texts.map(Name::new);
    if names.iter().any(|n| n.role == Role::Group) {
        return -1;
    }
    let level = names[0].level.max(names[1].level);
    if negation(&names[0], &names[1], texts).is_some() { level.max(PAIR) } else { level }
}

/// "Y, N" can be yes and no, or y events of n.
pub fn yes_no_letters(texts: [&str; 2]) -> bool {
    let t = texts.map(plain);
    t.iter().any(|w| w == "n") && t.iter().any(|w| w == "y" || w == "yes")
}

/// A lonely letter next to "N", other than the usual e, r and x for events.
pub fn unclear_letter(name: &str) -> bool {
    let p = plain(name);
    p.chars().count() == 1 && !["e", "r", "x"].contains(&p.as_str())
}
