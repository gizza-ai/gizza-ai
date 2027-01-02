//! Reads the four fields. Few forms, and everything else is an error with an example.
use crate::{Bonus, Pool, Problem, Tier, MAX_EXTRA, MAX_MAIN, MAX_SIZE};
use gizza_ai_number_text::shorten;

pub const MAX_CHARS: usize = 100;
/// The longest useful list, all 231 tiers of the largest format, has about 1,600.
pub const MAX_PAYING_CHARS: usize = 3000;

fn invalid<T>(message: String) -> Result<T, Problem> {
    Err(Problem::Invalid(message))
}

/// Byte order and direction marks come along when text is copied.
fn blank(c: char) -> bool {
    c.is_whitespace() || matches!(c, '\u{feff}' | '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

pub fn filled(text: &str) -> bool {
    !text.chars().all(blank)
}

/// In lower case, without what is harmless around a value: quotes, one mark at the end and
/// the field's own name in front with a colon.
fn tidy(text: &str, names: &[&str], max: usize) -> Result<String, Problem> {
    if text.chars().count() > max {
        return invalid(format!("\"{}\" is longer than {max} characters.", shorten(text, 30)));
    }
    let lower = text.to_ascii_lowercase();
    let mut t = lower.trim_matches(blank);
    for _ in 0..2 {
        for (open, close) in [('"', '"'), ('\'', '\''), ('“', '”')] {
            if let Some(inner) = t.strip_prefix(open).and_then(|t| t.strip_suffix(close)) {
                t = inner.trim_matches(blank);
            }
        }
        if let Some((name, value)) = t.split_once(':') {
            if names.contains(&name.trim_matches(blank)) {
                t = value.trim_matches(blank);
            }
        }
    }
    Ok(t.strip_suffix(['.', ',', '?']).unwrap_or(t).trim_end_matches(blank).to_string())
}

/// The digits in front and what follows them, without the spaces between.
fn leading(text: &str) -> Option<(u32, &str)> {
    let end = text.find(|c: char| !c.is_ascii_digit()).unwrap_or(text.len());
    let (digits, rest) = text.split_at(end);
    if digits.is_empty() {
        return None;
    }
    // Too many digits are above every limit anyway, and get that message.
    Some((digits.parse().unwrap_or(u32::MAX), rest.trim_start_matches(blank)))
}

fn whole(text: &str) -> Option<u32> {
    leading(text).filter(|(_, rest)| rest.is_empty()).map(|(n, _)| n)
}

/// `5 of 69`, `5 from 69`, `5 out of 69`, `5/69`, with or without `pick` in front.
fn pool(text: &str) -> Option<Pool> {
    let text = ["pick ", "choose "].iter().find_map(|p| text.strip_prefix(p)).unwrap_or(text);
    let (pick, rest) = leading(text.trim_start_matches(blank))?;
    let size = ["/", "of", "from", "out of"].iter().find_map(|s| rest.strip_prefix(s))?;
    Some(Pool { pick, size: whole(size.trim_start_matches(blank))? })
}

fn check(pool: Pool, text: &str, most: u32, example: &str) -> Result<Pool, Problem> {
    let Pool { pick, size } = pool;
    let shown = shorten(text, 40);
    if pick == 0 || size == 0 {
        return invalid(format!("\"{shown}\" has a zero in it. Both numbers must be at least 1, as in {example}."));
    }
    if pick > size {
        return invalid(format!("\"{shown}\" picks more numbers than there are. How many you pick comes first, then how many there are, as in {example}."));
    }
    if size > MAX_SIZE {
        return invalid(format!("\"{shown}\" has too many numbers to choose from: the limit is {MAX_SIZE}."));
    }
    if pick > most {
        return invalid(format!("\"{shown}\" picks too many numbers: the limit is {most} here."));
    }
    Ok(pool)
}

pub fn main(text: &str) -> Result<Pool, Problem> {
    if !filled(text) {
        return Err(Problem::Missing("Enter the main numbers, such as 5 of 69: how many you pick, and how many there are.".into()));
    }
    let t = tidy(text, &["main", "main numbers", "format"], MAX_CHARS)?;
    if let Some(found) = pool(&t) {
        return check(found, text, MAX_MAIN, "5 of 69 or 6/49");
    }
    let shown = shorten(text, 40);
    // "5 of 69 + 1 of 26" and "6/49 + 1": the kind of bonus must still be chosen.
    let two = ["+", "&", "plus", "and"].iter().filter_map(|s| t.split_once(s)).any(|(first, _)| pool(first.trim_end_matches(blank)).is_some());
    if two {
        return invalid(format!("\"{shown}\" has more than the main numbers. Keep only the first part here, such as 5 of 69. The bonus part goes in the field extra, and bonus says which kind it is: second_pool or same_pool."));
    }
    invalid(format!("\"{shown}\" could not be read as the main numbers. Write how many you pick and how many there are, such as 5 of 69 or 6/49."))
}

pub fn bonus(kind: &str, extra: &str, main: Pool, notes: &mut Vec<String>) -> Result<Bonus, Problem> {
    const KINDS: &str = "none (no bonus ball), second_pool (you also pick from a separate set of numbers, such as 1 of 26) or same_pool (an extra ball is drawn from the main numbers)";
    if !filled(kind) {
        return Err(Problem::Missing(format!("Choose the kind of bonus ball: {KINDS}.")));
    }
    let shown = shorten(extra, 40);
    let t = tidy(extra, &["extra", "bonus", "second pool", "bonus balls"], MAX_CHARS)?;
    match kind.trim_matches(blank).to_ascii_lowercase().replace([' ', '-'], "_").as_str() {
        "none" if matches!(t.as_str(), "" | "none" | "0") => Ok(Bonus::None),
        "none" => invalid(format!("No bonus ball is chosen, but extra is \"{shown}\". Leave extra empty, or set bonus to second_pool or same_pool.")),
        "second_pool" if t.is_empty() => Err(Problem::Missing("Enter in extra how many you pick from the second pool and how many there are, such as 1 of 26.".into())),
        "second_pool" => match pool(&t) {
            Some(found) => check(found, extra, MAX_EXTRA, "1 of 26 or 2 of 12").map(Bonus::Second),
            None => invalid(format!("\"{shown}\" could not be read as the second pool. Write in extra how many you pick and how many there are, such as 1 of 26. A pool from 0 to 9 has ten numbers: 1 of 10.")),
        },
        "same_pool" => {
            let balls = if t.is_empty() {
                notes.push("Calculated with 1 bonus ball. If more are drawn, enter how many in extra.".into());
                1
            } else if let Some(n) = whole(&t) {
                n
            } else if pool(&t).is_some() {
                return invalid(format!("With same_pool, extra is only how many bonus balls are drawn, such as 1, not \"{shown}\". If you pick the bonus number from a separate set, set bonus to second_pool."));
            } else {
                return invalid(format!("\"{shown}\" could not be read as a number of bonus balls. Write in extra a whole number, such as 1."));
            };
            if balls == 0 {
                return invalid("With same_pool at least 1 bonus ball is drawn. If there is none, set bonus to none.".into());
            }
            if balls > MAX_EXTRA {
                return invalid(format!("\"{shown}\" is too many bonus balls: the limit is {MAX_EXTRA}."));
            }
            if main.pick + balls > main.size {
                return invalid(format!("After {} of {} main numbers are drawn, {} are left. That is not enough for {balls} bonus {}.", main.pick, main.size, main.size - main.pick, if balls == 1 { "ball" } else { "balls" }));
            }
            Ok(Bonus::Same(balls))
        }
        _ => invalid(format!("\"{}\" is not a kind of bonus ball. Use {KINDS}.", shorten(kind, 40))),
    }
}

/// Marks the listed tiers. False if the list is empty.
pub fn mark_paying(text: &str, main: Pool, bonus: Bonus, tiers: &mut [Tier], notes: &mut Vec<String>) -> Result<bool, Problem> {
    // Advice that works in this format: its best tiers.
    let best: Vec<String> = tiers.iter().take(3).map(|t| tier_text(t.main, (bonus != Bonus::None).then_some(t.bonus))).collect();
    let example = best.join(", ");
    let t = tidy(text, &["paying", "paying tiers", "prizes", "prize tiers"], MAX_PAYING_CHARS)?;
    if t.is_empty() {
        if filled(text) {
            return invalid(format!("\"{}\" has no prize tiers. List them like this: {example}.", shorten(text, 40)));
        }
        return Ok(false);
    }
    let most = bonus.most();
    let mut seen: Vec<(u32, Option<u32>)> = Vec::new();
    let mut twice = Vec::new();
    // A line may end with a comma, and lines may be empty.
    let lines = t.lines().map(|l| l.trim_matches(blank)).filter(|l| !l.is_empty());
    let items = lines.flat_map(|l| l.strip_suffix([',', ';']).unwrap_or(l).split([',', ';']));
    for item in items.map(|i| i.trim_matches(blank)) {
        let shown = shorten(item, 40);
        if item.is_empty() {
            return invalid(format!("The list of paying tiers has an empty place. Put one comma between two tiers, such as {example}."));
        }
        let (m, b) = match item.split_once('+') {
            Some((m, "")) => {
                return invalid(format!("\"{}+\" is not clear: it can mean \"{0} or more\". List every tier that pays, such as {example}.", shorten(m, 20)));
            }
            Some((m, b)) => (whole(m.trim_end_matches(blank)), whole(b.trim_start_matches(blank)).map(Some)),
            None => (whole(item), Some(None)),
        };
        let (Some(m), Some(b)) = (m, b) else {
            return invalid(format!("\"{shown}\" could not be read as a prize tier. Write how many main numbers match, or main + bonus, with commas between the tiers: {example}."));
        };
        if m > main.pick {
            return invalid(format!("The tier \"{shown}\" needs {m} main numbers, but only {} are picked. Main numbers come first, then the bonus.", main.pick));
        }
        if b.is_some_and(|b| b > most) {
            return invalid(match bonus {
                Bonus::None => format!("The tier \"{shown}\" has a bonus ball, but bonus is none. Write only the main numbers, or choose second_pool or same_pool."),
                _ => format!("The tier \"{shown}\" needs more bonus numbers than can match, which is {most}. Main numbers come first, then the bonus."),
            });
        }
        if !tiers.iter().any(|t| t.main == m && b.is_none_or(|b| b == t.bonus)) {
            return invalid(match bonus {
                Bonus::Same(_) if b.is_some_and(|b| m + b > main.pick) => {
                    format!("The tier \"{shown}\" is impossible: a ticket has only {} numbers, and the bonus ball comes from the same pool.", main.pick)
                }
                _ => format!("The tier \"{shown}\" is impossible in this format: every ticket matches more than that."),
            });
        }
        if seen.contains(&(m, b)) {
            twice.push(tier_text(m, b));
        } else {
            seen.push((m, b));
        }
    }
    for tier in tiers.iter_mut() {
        tier.pays = seen.iter().any(|(m, b)| *m == tier.main && b.is_none_or(|b| b == tier.bonus));
    }
    // "4" is 4+0 on the list of one lottery, and 4 with or without the bonus ball on another.
    let open: Vec<u32> = seen
        .iter()
        .filter(|(m, b)| b.is_none() && tiers.iter().any(|t| t.main == *m && t.bonus > 0 && !seen.contains(&(*m, Some(t.bonus)))))
        .map(|(m, _)| *m)
        .collect();
    if !open.is_empty() {
        let list = open.iter().map(u32::to_string).collect::<Vec<_>>().join(", ");
        let mut note = format!("In the paying tiers, {list} {} read as with or without the bonus ball.", if open.len() == 1 { "was" } else { "were" });
        if let Some(m) = open.iter().find(|m| tiers.iter().any(|t| (t.main, t.bonus) == (**m, 0))) {
            note += &format!(" If only the result without it pays, write {m}+0.");
        }
        notes.push(note);
    }
    if !twice.is_empty() {
        notes.push(format!("Listed more than once, counted once: {}.", twice.join(", ")));
    }
    if tiers.first().is_some_and(|jackpot| !jackpot.pays) {
        notes.push("The jackpot is not in your list of paying tiers, so \"any prize\" leaves it out.".into());
    }
    Ok(true)
}

fn tier_text(m: u32, b: Option<u32>) -> String {
    b.map_or(m.to_string(), |b| format!("{m}+{b}"))
}
