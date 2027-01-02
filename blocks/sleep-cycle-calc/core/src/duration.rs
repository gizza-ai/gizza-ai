//! Reads one length of time in whole minutes: `90`, `90 min`, `5400 s`, `1.5 h`, `1 h 30 min`, `1h30` or `1:30`.
use gizza_ai_number_text as number;

pub fn cycle(text: &str, notes: &mut Vec<String>) -> Result<i32, String> {
    read("cycle_length", text, 70, 120, notes)
}

pub fn fall_asleep(text: &str, notes: &mut Vec<String>) -> Result<i32, String> {
    read("fall_asleep", text, 0, 60, notes)
}

enum Unit {
    Hour,
    Minute,
    Second,
}

fn unit(word: &str) -> Option<Unit> {
    match word {
        "h" | "hr" | "hrs" | "hour" | "hours" => Some(Unit::Hour),
        "m" | "min" | "mins" | "minute" | "minutes" => Some(Unit::Minute),
        "s" | "sec" | "secs" | "second" | "seconds" => Some(Unit::Second),
        _ => None,
    }
}

/// `1 h 30` becomes `1`, `h`, `30`.
fn tokens(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text.trim();
    while let Some(first) = rest.chars().next() {
        let letters = first.is_alphabetic();
        let end = rest.find(|c: char| c.is_alphabetic() != letters).unwrap_or(rest.len());
        let (token, tail) = rest.split_at(end);
        out.push(token.trim());
        rest = tail.trim_start();
    }
    out
}

fn whole(text: &str, max: i32) -> Option<i32> {
    (text.len() <= 2 && text.bytes().all(|b| b.is_ascii_digit())).then(|| text.parse().ok()).flatten().filter(|n| *n <= max)
}

fn read(name: &str, text: &str, min: i32, max: i32, notes: &mut Vec<String>) -> Result<i32, String> {
    let (example, hours) = if min > 0 { ("90 min", "1.5 h") } else { ("15 min", "0.25 h") };
    let unread = || format!("{name}: \"{text}\" is not one length of time. Write whole minutes such as {example}, or hours such as {hours}.");
    let lower = text.to_lowercase();
    let parts = tokens(&lower);

    // Hours and minutes together
    let pair = match parts.as_slice() {
        [one] if one.contains(':') => one.split_once(':').filter(|(_, m)| m.len() == 2),
        [h, w, m] if matches!(unit(w), Some(Unit::Hour)) => Some((*h, *m)),
        [h, w, m, v] if matches!((unit(w), unit(v)), (Some(Unit::Hour), Some(Unit::Minute))) => Some((*h, *m)),
        [_] | [_, _] => None,
        _ => return Err(unread()),
    };
    let mut advice = None;
    let minutes = if let Some((h, m)) = pair {
        let (h, m) = whole(h, 99).zip(whole(m, 59)).ok_or_else(unread)?;
        f64::from(h * 60 + m)
    } else {
        let (value, word) = match parts.as_slice() {
            [v] => (*v, None),
            [v, w] => (*v, Some(unit(w).ok_or_else(unread)?)),
            _ => return Err(unread()),
        };
        // `90 100` is two numbers, which the shared reader would join.
        if value.contains(char::is_whitespace) {
            return Err(unread());
        }
        let plain = number::read(value).map_err(|_| unread())?;
        let n = plain.to_f64().map_err(|_| unread())?;
        let (whole_part, decimals) = plain.plain.split_once('.').unwrap_or((&plain.plain, ""));
        // `1.30` and `1.30 h` can be 1.3 hours or 1 h 30 min. Refused if one of them is a length to use here.
        let unclear = || {
            let m = f64::from(whole(decimals, 59).filter(|m| *m > 0 && decimals.len() == 2)?);
            // 0.25 h and 0.50 h are a quarter and half an hour.
            if n < 0.0 || n == 0.25 || n == 0.5 {
                return None;
            }
            let (as_decimals, as_clock) = (n * 60.0, n.trunc() * 60.0 + m);
            let usable = |v: f64| (f64::from(min)..=f64::from(max)).contains(&v);
            if !usable(as_decimals) && !usable(as_clock) {
                return None;
            }
            let choices: Vec<String> = [as_decimals, as_clock].into_iter().filter(|v| usable(*v)).map(|v| format!("{} min", v.round())).collect();
            Some(format!("{name}: \"{text}\" can be {} hours, which is {} minutes, or {whole_part} h {m} min, which is {as_clock} minutes. Write {}.", number::plain(n, 12), number::plain(as_decimals, 12), choices.join(" or ")))
        };
        match word {
            Some(Unit::Minute) => n,
            Some(Unit::Second) => n / 60.0,
            Some(Unit::Hour) => match unclear() {
                Some(error) => return Err(error),
                None => in_hours(text, n, decimals, notes),
            },
            // No cycle takes 1 or 2 minutes, so a small number is in hours.
            None if min > 0 && n > 0.0 && n <= 2.0 => match unclear() {
                Some(error) => return Err(error),
                None => in_hours(text, n, if decimals.is_empty() { "0" } else { decimals }, notes),
            },
            // `0.25` minutes to fall asleep was most likely meant in hours.
            None if n > 0.0 && n < 2.0 => {
                if let Some(error) = unclear() {
                    return Err(error);
                }
                let (hours, m) = (number::plain(n, 12), n * 60.0);
                advice = Some(if m > f64::from(max) {
                    format!("If you mean hours, it is {} minutes, and the most is {max}. Write whole minutes, such as {example}.", number::plain(m, 12))
                } else if (m - m.round()).abs() < 1e-6 {
                    format!("If you mean hours, write {hours} h or {} min.", m.round())
                } else {
                    format!("If you mean hours, write whole minutes, such as {} min.", m.round())
                });
                n
            }
            None => n,
        }
    };
    let rounded = minutes.round();
    let exact = (minutes - rounded).abs() < 1e-6;
    let used = if exact { rounded } else { minutes };
    if !(f64::from(min)..=f64::from(max)).contains(&used) {
        let is = if used.abs() < 1e6 { format!("\"{text}\" is {} minutes", number::plain(used, 8)) } else { format!("\"{text}\" is too long") };
        return Err(format!("{name}: {is}. Use {min} to {max} minutes, such as {example}."));
    }
    if !exact {
        return Err(match advice {
            Some(advice) => format!("{name}: \"{text}\" has no unit, so it is in minutes, and it is not a whole number of minutes. {advice}"),
            None => format!("{name}: \"{text}\" is not a whole number of minutes. Write whole minutes, such as {rounded} min."),
        });
    }
    Ok(rounded as i32)
}

fn in_hours(text: &str, n: f64, decimals: &str, notes: &mut Vec<String>) -> f64 {
    let minutes = n * 60.0;
    if !decimals.is_empty() {
        notes.push(format!("\"{text}\" was read as {} hours, which is {} minutes.", number::plain(n, 12), number::plain(minutes, 12)));
    }
    minutes
}
