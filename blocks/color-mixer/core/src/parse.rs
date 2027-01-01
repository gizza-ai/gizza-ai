//! Reads the list of colors and their shares.
use crate::color::{Color, Space};
use crate::names::NAMED;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Share {
    Percent(f64),
    Parts(f64),
}

#[derive(Debug, Clone)]
pub struct Item {
    pub color: Color,
    /// The color as CSS text that means the same: `ff0000` becomes `#ff0000`.
    pub text: String,
    pub share: Option<Share>,
}

pub const MAX_COLORS: usize = 16;
pub const MAX_CHARS: usize = 2000;

/// For error messages: the start of what was typed.
pub fn quote(s: &str) -> String {
    let short: String = s.chars().take(40).collect();
    format!("\"{short}{}\"", if short.len() < s.len() { "..." } else { "" })
}

pub fn items(list: &str, notes: &mut Vec<String>) -> Result<Vec<Item>, String> {
    if list.chars().count() > MAX_CHARS {
        return Err(format!("The list of colors is too long. The limit is {MAX_CHARS} characters."));
    }
    if list.to_ascii_lowercase().contains("color-mix") {
        return Err("Give the colors only, without color-mix(): for color-mix(in lch, red 30%, blue) write red 30%, blue and set the space to lch. Mix nested ones step by step.".into());
    }
    let parts = split(list)?;
    if parts.len() < 2 {
        let got = if parts.is_empty() { "none".to_string() } else { format!("only {}", quote(&parts[0])) };
        return Err(format!("Give at least two colors, one per line or with commas between them, such as red 30%, blue 70%. There is {got}."));
    }
    if parts.len() > MAX_COLORS {
        return Err(format!("There are {} colors. The limit is {MAX_COLORS}.", parts.len()));
    }
    parts.iter().map(|p| item(p, notes)).collect()
}

/// Commas, semicolons and line breaks separate colors, except inside of parentheses.
fn split(list: &str) -> Result<Vec<String>, String> {
    let (mut parts, mut part, mut open) = (Vec::new(), String::new(), false);
    for ch in list.chars() {
        match ch {
            '(' if open => return Err(format!("There is a parenthesis inside of another in {}. calc() and var() cannot be used here.", quote(part.trim()))),
            '(' => open = true,
            ')' if !open => return Err(format!("There is a ) without a ( after {}.", quote(part.trim()))),
            ')' => {
                open = false;
                // So that rgb(1 2 3)50% is a color and a share.
                part.push_str(") ");
                continue;
            }
            ',' | ';' | '\n' | '\r' if !open => {
                parts.push(std::mem::take(&mut part));
                continue;
            }
            _ => {}
        }
        part.push(ch);
    }
    if open {
        return Err(format!("The ) is missing in {}.", quote(part.trim())));
    }
    parts.push(part);
    Ok(parts.iter().map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect())
}

/// A plain decimal number. Unlike `parse::<f64>` alone, not `inf` or `nan`.
fn number(s: &str) -> Option<f64> {
    let plain = s.chars().all(|c| c.is_ascii_digit() || "+-.eE".contains(c));
    s.parse::<f64>().ok().filter(|v| plain && v.is_finite())
}

/// Splits at spaces outside of parentheses, and joins `50 %` to `50%`.
fn words(part: &str) -> Vec<String> {
    let (mut words, mut depth) = (vec![String::new()], 0);
    for ch in part.chars() {
        match ch {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if ch.is_whitespace() && depth == 0 {
            words.push(String::new());
        } else if let Some(word) = words.last_mut() {
            word.push(ch);
        }
    }
    let mut joined: Vec<String> = Vec::new();
    for word in words.into_iter().filter(|w| !w.is_empty()) {
        match joined.last_mut() {
            Some(last) if word == "%" && number(last).is_some() => last.push('%'),
            _ => joined.push(word),
        }
    }
    joined
}

fn item(part: &str, notes: &mut Vec<String>) -> Result<Item, String> {
    let (mut shares, mut colors) = (Vec::new(), Vec::new());
    for word in words(part) {
        if number(word.strip_suffix('%').unwrap_or(&word)).is_some() {
            shares.push(word);
        } else {
            colors.push(word);
        }
    }
    let here = quote(part);
    if colors.is_empty() {
        return Err(format!("{here} is a number without a color. Write a share next to its color, such as red 30%. A hex color of digits needs a # (#808080), RGB numbers need rgb(255 0 0), and decimals need a point, not a comma (33.3%)."));
    }
    let glued = colors.concat().to_ascii_lowercase();
    if colors.len() > 1 && named(&glued).is_some() {
        return Err(format!("{here}: write the CSS color name as one word, {glued}. For two colors put a comma between them."));
    }
    if colors.len() > 1 {
        // "dusty rose" is not two colors: say which word is unknown.
        for word in &colors {
            color(word, &mut Vec::new())?;
        }
        return Err(format!("{here} has more than one color. Put a comma or a line break between colors."));
    }
    if shares.len() > 1 {
        return Err(format!("{here} has more than one share. Write one number per color, and put a comma or a line break between colors."));
    }
    let share = shares.first().map(|s| share(s, part)).transpose()?;
    let (color, text) = color(&colors[0], notes)?;
    Ok(Item { color, text, share })
}

fn share(word: &str, part: &str) -> Result<Share, String> {
    let here = quote(part);
    let (digits, percent) = match word.strip_suffix('%') {
        Some(d) => (d, true),
        None => (word, false),
    };
    let v = number(digits).ok_or_else(|| format!("{here}: {} is not a number.", quote(word)))?;
    if v < 0.0 {
        return Err(format!("{here}: a share cannot be negative."));
    }
    if percent {
        if v > 100.0 {
            return Err(format!("{here}: a percentage must be from 0% to 100%. For a ratio leave out all the % signs, such as red 200, blue 100."));
        }
        return Ok(Share::Percent(v));
    }
    let leading_zero = digits.len() > 1 && digits.starts_with('0') && !digits.starts_with("0.");
    if v > 1000.0 || leading_zero {
        return Err(format!("{here}: the number {word} is not a share. Parts can be from 0 to 1000. If it is a hex color, write #{word} and a comma between the colors."));
    }
    Ok(Share::Parts(v))
}

fn named(name: &str) -> Option<u32> {
    NAMED.binary_search_by(|(n, _)| (*n).cmp(name)).ok().map(|i| NAMED[i].1)
}

fn color(word: &str, notes: &mut Vec<String>) -> Result<(Color, String), String> {
    let lower = word.to_ascii_lowercase();
    if let Some(rgb) = named(&lower) {
        let c = [rgb >> 16, rgb >> 8 & 255, rgb & 255].map(|b| b as f64 / 255.0);
        return Ok((Color::new(Space::Srgb, c, 1.0), lower));
    }
    if lower == "transparent" {
        return Ok((Color::new(Space::Srgb, [0.0; 3], 0.0), lower));
    }
    if let Some((name, args)) = lower.strip_suffix(')').and_then(|s| s.split_once('(')) {
        return function(name.trim(), args, word, notes);
    }
    let digits = lower.strip_prefix('#').unwrap_or(&lower);
    let hex: Option<Vec<u32>> = digits.chars().map(|c| c.to_digit(16)).collect();
    if let Some(hex) = hex.filter(|h| !h.is_empty()) {
        let bytes: Vec<f64> = match hex.len() {
            3 | 4 => hex.iter().map(|d| (d * 17) as f64 / 255.0).collect(),
            6 | 8 => hex.chunks(2).map(|d| (d[0] * 16 + d[1]) as f64 / 255.0).collect(),
            n => return Err(format!("{} has {n} hex digits. A hex color has 3, 4, 6 or 8.", quote(word))),
        };
        let alpha = bytes.get(3).copied().unwrap_or(1.0);
        return Ok((Color::new(Space::Srgb, [bytes[0], bytes[1], bytes[2]], alpha), format!("#{digits}")));
    }
    if lower.starts_with("0x") {
        return Err(format!("{}: write it as #rrggbb or #rrggbbaa. In 0x numbers the alpha may come first or last, so they are not read here.", quote(word)));
    }
    Err(format!("{} is not a color. Use hex (#ff0000), a CSS name, or rgb(), hsl(), hwb(), lab(), lch(), oklab(), oklch(), color(srgb ...) or color(display-p3 ...).", quote(word)))
}

/// What a component is: its limits, and the number that 100% stands for.
#[derive(Clone, Copy)]
enum Kind {
    Hue,
    Number { min: f64, max: f64, full: f64 },
}

fn function(name: &str, args: &str, word: &str, notes: &mut Vec<String>) -> Result<(Color, String), String> {
    let here = quote(word);
    let num = |min: f64, max: f64, full: f64| Kind::Number { min, max, full };
    let pct = num(0.0, 100.0, 100.0);
    let (space, kinds) = match name {
        "rgb" | "rgba" => (Space::Srgb, [num(0.0, 255.0, 255.0); 3]),
        "hsl" | "hsla" => (Space::Hsl, [Kind::Hue, pct, pct]),
        "hwb" => (Space::Hwb, [Kind::Hue, pct, pct]),
        "lab" => (Space::Lab, [pct, num(-1000.0, 1000.0, 125.0), num(-1000.0, 1000.0, 125.0)]),
        "lch" => (Space::Lch, [pct, num(0.0, 1000.0, 150.0), Kind::Hue]),
        "oklab" => (Space::Oklab, [num(0.0, 1.0, 1.0), num(-1.0, 1.0, 0.4), num(-1.0, 1.0, 0.4)]),
        "oklch" => (Space::Oklch, [num(0.0, 1.0, 1.0), num(0.0, 1.0, 0.4), Kind::Hue]),
        "color" => match args.split_whitespace().next() {
            Some("srgb") => (Space::Srgb, [num(-2.0, 2.0, 1.0); 3]),
            Some("srgb-linear") => (Space::Linear, [num(-2.0, 2.0, 1.0); 3]),
            Some("display-p3") => (Space::P3, [num(-2.0, 2.0, 1.0); 3]),
            _ => return Err(format!("{here}: color() can be used with srgb, srgb-linear and display-p3 here, such as color(display-p3 1 0 0).")),
        },
        _ => return Err(format!("{here}: {name}() is not known here. Use rgb(), hsl(), hwb(), lab(), lch(), oklab(), oklch() or color().")),
    };
    let args = if name == "color" { args.trim_start().split_once(char::is_whitespace).map_or("", |(_, rest)| rest) } else { args };
    let parts: Vec<&str> = if args.contains(',') {
        args.split(',').map(str::trim).collect()
    } else {
        let (main, alpha) = args.split_once('/').map_or((args, None), |(m, a)| (m, Some(a.trim())));
        let main: Vec<&str> = main.split_whitespace().collect();
        if main.len() != 3 {
            return Err(format!("{here} needs 3 values, with a / before the alpha if there is one, such as rgb(255 0 0 / 50%). It has {}.", main.len()));
        }
        main.into_iter().chain(alpha).collect()
    };
    if parts.len() != 3 && parts.len() != 4 {
        return Err(format!("{here} needs 3 values and at most an alpha. It has {}. Write decimals with a point, not a comma.", parts.len()));
    }

    let mut c = [None; 3];
    for (i, kind) in kinds.into_iter().enumerate() {
        c[i] = component(parts[i], kind).map_err(|e| format!("{here}: {e}"))?;
    }
    let alpha = match parts.get(3) {
        Some(a) => component(a, num(0.0, 1.0, 1.0)).map_err(|e| format!("{here}: alpha: {e}"))?,
        None => Some(1.0),
    };

    // Values from 0 to 1 where CSS has 0 to 255 or 0% to 100%.
    let max = |from: usize| c[from..].iter().flatten().fold(0.0, |a: f64, b| a.max(*b));
    let plain = |i: usize| !parts[i].ends_with('%') && parts[i] != "none";
    if name.starts_with("rgb") && (0..3).any(plain) && !(0..3).any(|i| parts[i].ends_with('%')) && max(0) <= 1.0 && max(0) > 0.0 {
        if c.iter().flatten().any(|v| v.fract() != 0.0) {
            return Err(format!("{here}: rgb() values run from 0 to 255. For values from 0 to 1 write color(srgb {}).", parts[..3].join(" ")));
        }
        notes.push(format!("{here} was read on the scale from 0 to 255, as CSS does, so it is almost black. For a scale from 0 to 1 write color(srgb {}).", parts[..3].join(" ")));
    }
    if matches!(space, Space::Hsl | Space::Hwb) && (plain(1) || plain(2)) && max(1) <= 1.0 && max(1) > 0.0 {
        return Err(format!("{here}: without a % sign, 1 could mean 1% or 100%. Write the last two values with a % sign, such as 50%."));
    }
    if matches!(space, Space::Lab | Space::Lch) && plain(0) && c[0].is_some_and(|l| l > 0.0 && l <= 1.0) {
        return Err(format!("{here}: the lightness of {name}() runs from 0 to 100. Write it with a % sign, such as 50%."));
    }

    let mut texts: Vec<String> = parts.iter().map(|p| p.replace('°', "deg")).collect();
    if matches!(space, Space::Hsl | Space::Hwb) {
        for t in texts[1..3].iter_mut().filter(|t| !t.ends_with('%') && *t != "none") {
            t.push('%');
        }
    }
    let prefix = match (name, space) {
        ("color", s) => format!("color({} ", s.name()),
        _ => format!("{}(", space_function(space)),
    };
    let tail = texts.get(3).map(|a| format!(" / {a}")).unwrap_or_default();
    let text = format!("{prefix}{}{tail})", texts[..3].join(" "));
    if name.starts_with("rgb") {
        c = c.map(|v| v.map(|v| v / 255.0));
    }
    Ok((Color { space, c, alpha }, text))
}

fn space_function(space: Space) -> &'static str {
    if space == Space::Srgb { "rgb" } else { space.name() }
}

fn component(word: &str, kind: Kind) -> Result<Option<f64>, String> {
    if word == "none" {
        return Ok(None);
    }
    let bad = || format!("{} is not a number that can be used here.", quote(word));
    match kind {
        Kind::Hue => {
            let units = [("deg", 1.0), ("°", 1.0), ("grad", 0.9), ("rad", 180.0 / std::f64::consts::PI), ("turn", 360.0)];
            let (digits, scale) = units.iter().find_map(|(u, s)| Some((word.strip_suffix(u)?, *s))).unwrap_or((word, 1.0));
            let v = number(digits).ok_or_else(bad)?;
            if v.abs() > 1e6 {
                return Err(format!("the hue {} is too large.", quote(word)));
            }
            Ok(Some(v * scale))
        }
        Kind::Number { min, max, full } => {
            let (digits, percent) = word.strip_suffix('%').map_or((word, false), |d| (d, true));
            let v = number(digits).ok_or_else(bad)?;
            let v = if percent { v / 100.0 * full } else { v };
            if v < min || v > max {
                let percent = |x: f64| x / full * 100.0;
                return Err(format!("{} is out of range. Use {min} to {max}, or {}% to {}%.", quote(word), percent(min), percent(max)));
            }
            Ok(Some(v))
        }
    }
}
