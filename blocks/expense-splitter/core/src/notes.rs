//! Checks of the whole text, and the notes that say how it was read.

use crate::names::{are_close, bad_remark, key, words};
use crate::read::{Read, What};
use crate::Cost;
use std::collections::HashSet;

/// `Line 3`, `Lines 1, 4 and 6`, or the first ones.
pub fn lines(numbers: &[usize]) -> String {
    const SHOWN: usize = 8;
    let text: Vec<String> = numbers.iter().take(SHOWN).map(usize::to_string).collect();
    match text.as_slice() {
        [one] => format!("Line {one}"),
        all if numbers.len() > SHOWN => format!("Lines {} and {} more", all.join(", "), numbers.len() - SHOWN),
        [first @ .., last] => format!("Lines {} and {last}", first.join(", ")),
        [] => String::new(),
    }
}

/// Refuses names after "for" that are not known as people, and remarks with people in them.
pub fn check_people(read: &Read) -> Result<(), String> {
    let people = &read.people;
    for id in 0..people.spellings.len() {
        let key = key(people.name(id));
        let words: Vec<&str> = key.split(' ').collect();
        if words.len() > 1 && words.iter().all(|w| people.by_key.contains_key(*w)) {
            let separate: Vec<&str> = people.name(id).split(' ').collect();
            return Err(format!("Line {}: \"{}\" looks like {} people who are also named on their own. Put commas between them: \"{}\". If it is one person, write a hyphen: \"{}\".", people.lines[id][0], people.name(id), words.len(), separate.join(", "), separate.join("-")));
        }
    }
    // "Ann paid 90 for tacos and ramen" has the same form as "for Bob and Cy". So people are those who
    // pay, give or receive, and those with a capital letter who share a cost with one of them.
    let mut known = vec![false; people.spellings.len()];
    for entry in &read.entries {
        known[entry.payer] = true;
        if let What::Repayment(to) = entry.what {
            known[to] = true;
        }
    }
    let lists = || read.entries.iter().filter_map(|e| if let What::Cost(Some(sharers)) = &e.what { Some((e.line, sharers)) } else { None });
    let beside: Vec<usize> = lists().filter(|(_, sharers)| sharers.iter().any(|who| known[*who])).flat_map(|(_, sharers)| sharers.iter().copied()).collect();
    for who in beside {
        known[who] |= people.spellings[who].iter().any(|s| !s.starts_with(char::is_lowercase));
    }
    for (line, sharers) in lists() {
        if let Some(who) = sharers.iter().find(|who| !known[**who]) {
            return Err(format!("Line {line}: \"{}\" is not known as a person. After \"for\" come only the people who share: \"Ann paid 90 for Ann, Bob, Cy\". What was bought goes in brackets, \"Ann paid 90 (dinner)\", or in a CSV under the heading note. A person who pays nothing needs a line such as \"Dee paid 0\" (in a CSV: a row with the amount 0).", people.name(*who)));
        }
    }
    let named: HashSet<String> = people.names().into_iter().flat_map(words).collect();
    for entry in &read.entries {
        if let Some(remark) = entry.remark.as_ref().filter(|r| words(r).iter().any(|w| named.contains(w))) {
            return Err(format!("Line {}: {}", entry.line, bad_remark(remark)));
        }
    }
    Ok(())
}

pub fn notes(read: &Read, costs: &[Cost], fewest: bool) -> Vec<String> {
    let people = &read.people;
    let count = people.spellings.len();
    let mut notes = Vec::new();

    let without_payer: Vec<usize> = costs.iter().filter(|c| c.amount > 0 && c.shares.iter().all(|(who, _)| *who != c.payer)).map(|c| c.line).collect();
    if let Some(first) = costs.iter().find(|c| Some(&c.line) == without_payer.first()) {
        let payer = people.name(first.payer);
        notes.push(match without_payer.len() {
            1 => format!("Line {}: {payer} paid but has no share, because {payer} is not named after \"for\".", first.line),
            _ => format!("{}: the person who paid has no share, because they are not named after \"for\".", lines(&without_payer)),
        });
    }
    if costs.iter().any(|c| c.everyone && c.amount > 0) {
        notes.push(format!("A cost without names is shared by everyone who is named anywhere in the text ({count} people). To add somebody who is missing, enter them with the amount 0, such as \"Dee paid 0\"."));
    }
    notes.extend(read.notes.iter().cloned());

    for spellings in people.spellings.iter().filter(|s| s.len() > 1) {
        let quoted: Vec<String> = spellings.iter().take(4).map(|s| format!("\"{s}\"")).collect();
        notes.push(format!("{} were counted as one person, {}.", quoted.join(" and "), spellings[0]));
    }
    let mut close = Vec::new();
    for a in 0..count {
        for b in a + 1..count {
            let (fewer, more) = (people.lines[a].len().min(people.lines[b].len()), people.lines[a].len().max(people.lines[b].len()));
            if are_close(people.name(a), people.name(b), fewer == 1 && more > 1) {
                close.push(format!("\"{}\" and \"{}\" were counted as two people. If they are one person, write the name the same in every line.", people.name(a), people.name(b)));
            }
        }
    }
    if close.len() > 5 {
        let more = close.len() - 5;
        close.truncate(5);
        close.push(format!("There {} more with names that differ this little. Check the names in the table.", if more == 1 { "is 1 pair".into() } else { format!("are {more} pairs") }));
    }
    notes.extend(close);

    if read.entries.iter().any(|e| e.remark.is_some()) {
        notes.push("What was bought is only shown. It is not used for the split.".into());
    }
    if !fewest {
        notes.push("So many people have different balances that the smallest number of payments was not searched for. These payments are correct, but fewer may be possible.".into());
    }
    let uneven = costs.iter().filter(|c| c.shares.first().map(|s| s.1) != c.shares.last().map(|s| s.1)).count();
    if uneven > 0 {
        let unit = if read.currency.decimals == 0 { "1" } else { "0.01" };
        let (what, verb) = if uneven == 1 { ("1 cost", "does") } else { (&*format!("{uneven} costs"), "do") };
        notes.push(format!("{what} {verb} not divide evenly. The people who are named first get a share that is {unit} higher."));
    }
    if costs.iter().all(|c| c.amount == 0) {
        notes.push(if read.entries.iter().any(|e| matches!(e.what, What::Repayment(_))) { "There are no costs to share, so the balances come from repayments only." } else { "All amounts are 0, so there is nothing to share." }.into());
    }
    notes
}
