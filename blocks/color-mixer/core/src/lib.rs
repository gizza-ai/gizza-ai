//! Mixes colors by the rules of CSS color-mix().
//! https://www.w3.org/TR/css-color-5/#color-mix (N colors: https://drafts.csswg.org/css-color-5/)
mod color;
mod names;
mod parse;
#[cfg(test)]
mod tests;

pub use color::{Color, Space};
pub use parse::{MAX_CHARS, MAX_COLORS};
use parse::{Item, Share};
use serde::Serialize;

pub const SPACES: [&str; 8] = ["oklab", "oklch", "srgb", "srgb-linear", "lab", "lch", "hsl", "hwb"];
pub const MAX_STEPS: i64 = 32;

#[derive(Debug, Clone, Serialize)]
pub struct Input {
    pub color: String,
    pub hex: String,
    /// The share used, after scaling the shares to 100.
    pub percent: f64,
    /// The share as typed.
    #[serde(skip)]
    pub share: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Step {
    /// The share of the second color.
    pub percent: f64,
    pub hex: String,
    pub css: String,
    pub gamut_mapped: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Mixed {
    pub hex: String,
    pub rgb: String,
    pub hsl: String,
    pub oklch: String,
    pub css: String,
    pub space: &'static str,
    pub alpha: f64,
    pub gamut_mapped: bool,
    pub colors: Vec<Input>,
    pub steps: Vec<Step>,
    pub notes: Vec<String>,
}

fn round(v: f64, places: i32) -> f64 {
    let scale = 10f64.powi(places);
    // Adding 0 turns -0 into 0.
    (v * scale).round() / scale + 0.0
}

fn hue(v: f64) -> f64 {
    round(v, 2) % 360.0
}

/// 127.5 is 128 as in browsers, also if it was computed as 127.49999999999999.
fn byte(v: f64) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0 + 1e-9).round() as u8
}

fn hex(rgb: [f64; 3], alpha: f64) -> String {
    let [r, g, b] = rgb.map(byte);
    let a = byte(alpha);
    if alpha < 1.0 { format!("#{r:02x}{g:02x}{b:02x}{a:02x}") } else { format!("#{r:02x}{g:02x}{b:02x}") }
}

/// A computed alpha such as 0.9999999999999999 is 1.
fn alpha_of(color: &Color) -> f64 {
    round(color.alpha.unwrap_or(0.0), 9)
}

fn percent(v: f64) -> String {
    format!("{}%", round(v, 6))
}

fn space_named(name: &str) -> Result<Space, String> {
    let name = name.trim().to_ascii_lowercase();
    Ok(match name.as_str() {
        "" | "oklab" => Space::Oklab,
        "oklch" => Space::Oklch,
        "srgb" => Space::Srgb,
        "srgb-linear" => Space::Linear,
        "lab" => Space::Lab,
        "lch" => Space::Lch,
        "hsl" => Space::Hsl,
        "hwb" => Space::Hwb,
        _ => return Err(format!("The space {} is not known. Use one of {}.", parse::quote(&name), SPACES.join(", "))),
    })
}

/// Shares in percent that add up to 100 (or to 0, if all are 0), the sum of the shares before
/// that, at most 100, and what to tell about it.
/// https://drafts.csswg.org/css-values-5/#normalize-mix-percentages
fn normalize(items: &[Item], notes: &mut Vec<String>) -> Result<(Vec<f64>, f64), String> {
    let parts: Vec<Option<f64>> = items.iter().map(|i| if let Some(Share::Parts(v)) = i.share { Some(v) } else { None }).collect();
    let percents: Vec<Option<f64>> = items.iter().map(|i| if let Some(Share::Percent(v)) = i.share { Some(v) } else { None }).collect();
    let list = |p: &[f64]| items.iter().zip(p).map(|(i, p)| format!("{} {}%", i.text, round(*p, 2))).collect::<Vec<_>>().join(", ");
    if parts.iter().any(Option::is_some) {
        let Some(values) = parts.iter().copied().collect::<Option<Vec<f64>>>() else {
            return Err("Some shares are numbers without a % sign and others are not. Give every color a % (red 30%, blue 70%) or give every color a number of parts (red 3, blue 7).".into());
        };
        let sum: f64 = values.iter().sum();
        if sum <= 0.0 {
            return Err("All the parts are 0. Give at least one color more than 0 parts.".into());
        }
        let p: Vec<f64> = values.iter().map(|v| v / sum * 100.0).collect();
        notes.push(format!("The numbers without a % sign were read as parts of {}: {}. For percentages add the % signs.", round(sum, 6), list(&p)));
        return Ok((p, 100.0));
    }
    let given: f64 = percents.iter().flatten().sum();
    let missing = percents.iter().filter(|p| p.is_none()).count();
    // 33.3 + 66.7 may not be exactly 100.
    let given = round(given, 9);
    let rest = if missing > 0 { (100.0 - given).max(0.0) / missing as f64 } else { 0.0 };
    let p: Vec<f64> = percents.iter().map(|p| p.unwrap_or(rest)).collect();
    let sum = if missing > 0 { given.max(100.0) } else { given };
    if sum == 0.0 {
        notes.push("Every color has 0%, so the result is fully transparent, as in CSS.".into());
        return Ok((p, 0.0));
    }
    if missing > 0 && rest == 0.0 {
        notes.push(format!("The given percentages already add up to {given}%, so the colors without one got 0%."));
    }
    let scaled: Vec<f64> = p.iter().map(|v| v / sum * 100.0).collect();
    if sum > 100.0 {
        notes.push(format!("The percentages add up to {sum}%, so they were scaled to 100%: {}.", list(&scaled)));
    } else if sum < 100.0 {
        notes.push(format!("The percentages add up to {sum}%. As in CSS, the mix is {} and its alpha is multiplied by {}. For an opaque mix let them add up to 100%.", list(&scaled), round(sum / 100.0, 6)));
    }
    Ok((scaled, sum.min(100.0)))
}

/// color-mix() for two colors, and nested ones for more: browsers cannot take a longer list yet.
fn css(items: &[Item], space: Space, p: &[f64], sum: f64) -> String {
    let name = space.name();
    if let [a, b] = items {
        let share = |i: &Item, p: f64| match i.share {
            Some(Share::Percent(v)) => format!("{} {}", i.text, percent(v)),
            Some(Share::Parts(_)) => format!("{} {}", i.text, percent(p)),
            None => i.text.clone(),
        };
        // Rounded shares may not add up to 100, which would change the alpha.
        let second = if let Some(Share::Parts(_)) = b.share { b.text.clone() } else { share(b, p[1]) };
        return format!("color-mix(in {name}, {}, {second})", share(a, p[0]));
    }
    let (mut text, mut total) = (items[0].text.clone(), p[0]);
    for (i, item) in items.iter().enumerate().skip(1) {
        let both = total + p[i];
        let t = if both > 0.0 { p[i] / both * 100.0 } else { 50.0 };
        text = if i + 1 == items.len() && sum < 100.0 {
            format!("color-mix(in {name}, {text} {}, {} {})", percent((100.0 - t) * sum / 100.0), item.text, percent(t * sum / 100.0))
        } else if percent(t) == "50%" {
            format!("color-mix(in {name}, {text}, {})", item.text)
        } else {
            format!("color-mix(in {name}, {text}, {} {})", item.text, percent(t))
        };
        total = both;
    }
    text
}

/// Mixes colors of one space one after the other, as color-mix() does.
/// https://drafts.csswg.org/css-color-5/#color-mix-result
fn blend(colors: &[Color], p: &[f64], notes: &mut Vec<String>) -> Color {
    let (mut mixed, mut total) = (colors[0], p[0]);
    for (next, share) in colors.iter().zip(p).skip(1) {
        total += share;
        let before = mixed;
        mixed = mixed.interpolate(next, if total > 0.0 { share / total } else { 0.5 });
        let hue_of = |c: &Color| c.space.hue().and_then(|i| c.c[i]).map(|h| h.rem_euclid(360.0));
        if let (Some(a), Some(b), Some(via)) = (hue_of(&before), hue_of(next), hue_of(&mixed)) {
            if ((a - b).abs() - 180.0).abs() < 1e-6 {
                notes.push(format!("The hues {} and {} are exactly opposite, so both ways around the color circle are equally short. The mix has hue {}, as in CSS.", hue(a), hue(b), hue(via)));
            }
        }
    }
    mixed
}

/// Mix the colors of a list such as `red 30%, blue 70%`. An empty space is oklab. `steps` above 0
/// also gives that many colors from the first color to the second.
pub fn mix(colors: &str, space: &str, steps: i64) -> Result<Mixed, String> {
    let space = space_named(space)?;
    let mut notes = Vec::new();
    let items = parse::items(colors, &mut notes)?;
    if steps != 0 && !(2..=MAX_STEPS).contains(&steps) {
        return Err(format!("steps must be 0 for none, or a whole number from 2 to {MAX_STEPS}. It counts both ends."));
    }
    if steps != 0 && items.len() != 2 {
        return Err(format!("Steps go from one color to another, but there are {} colors. Give two colors, or set steps to 0.", items.len()));
    }
    let (p, sum) = normalize(&items, &mut notes)?;
    let converted: Vec<Color> = items.iter().map(|i| i.color.to(space)).collect();
    let mut mixed = blend(&converted, &p, &mut notes).without_none();
    mixed.alpha = mixed.alpha.map(|a| a * sum / 100.0);
    if space.hue().is_some() && items.len() > 2 {
        notes.push(format!("In {} the order of three or more colors matters. They were mixed one after the other, in the order given.", space.name()));
    }

    let alpha = alpha_of(&mixed);
    let (rgb, gamut_mapped) = color::map_to_srgb(&mixed);
    if gamut_mapped {
        let clipped = hex(color::clip(mixed.srgb()), alpha);
        let mapped = hex(rgb, alpha);
        let clip = if clipped == mapped { String::new() } else { format!(" A browser that cuts off each channel instead shows {clipped} on an sRGB screen.") };
        notes.push(format!("This mix is outside of sRGB. The hex, rgb() and hsl() values are the closest sRGB color by the CSS gamut mapping method, which lowers the chroma. The oklch() value is the exact mix.{clip}"));
    }

    let ends = [&converted[0], &converted[1]];
    let steps: Vec<Step> = (0..steps)
        .map(|i| {
            let t = i as f64 / (steps - 1) as f64;
            let c = ends[0].interpolate(ends[1], t).without_none();
            let (rgb, gamut_mapped) = color::map_to_srgb(&c);
            Step {
                percent: round(t * 100.0, 4),
                hex: hex(rgb, alpha_of(&c)),
                css: format!("color-mix(in {}, {}, {} {})", space.name(), items[0].text, items[1].text, percent(t * 100.0)),
                gamut_mapped,
            }
        })
        .collect();
    if !steps.is_empty() && items.iter().any(|i| i.share.is_some()) {
        notes.push("The steps are evenly spaced from the first color to the second. They do not use the shares.".into());
    }
    let mapped = steps.iter().filter(|s| s.gamut_mapped).count();
    if mapped > 0 {
        notes.push(format!("{mapped} of the {} steps {} outside of sRGB and shown as the closest sRGB color.", steps.len(), if mapped == 1 { "is" } else { "are" }));
    }

    let tail = if alpha < 1.0 { format!(" / {}", round(alpha, 4)) } else { String::new() };
    let [r, g, b] = rgb.map(byte);
    let hsl = Color::new(Space::Srgb, rgb, 1.0).to(Space::Hsl).values();
    let ok = mixed.to(Space::Oklch).values();
    let chroma = round(ok[1], 4);
    Ok(Mixed {
        hex: hex(rgb, alpha),
        rgb: format!("rgb({r} {g} {b}{tail})"),
        hsl: format!("hsl({} {}% {}%{tail})", hue(hsl[0]), round(hsl[1], 2), round(hsl[2], 2)),
        oklch: format!("oklch({}% {chroma} {}{tail})", round(ok[0] * 100.0, 2), if chroma == 0.0 { 0.0 } else { hue(ok[2]) }),
        css: css(&items, space, &p, sum),
        space: space.name(),
        alpha: round(alpha, 4),
        gamut_mapped,
        colors: items
            .iter()
            .zip(&p)
            .map(|(i, p)| Input {
                color: i.text.clone(),
                hex: hex(color::map_to_srgb(&i.color.without_none()).0, alpha_of(&i.color)),
                percent: round(*p, 4),
                share: match i.share {
                    Some(Share::Percent(v)) => format!("{v}%"),
                    Some(Share::Parts(v)) => v.to_string(),
                    None => String::new(),
                },
            })
            .collect(),
        steps,
        notes,
    })
}

/// The steps field of the page. Empty is none.
pub fn steps_field(text: &str) -> Result<i64, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(0);
    }
    text.parse().map_err(|_| format!("steps must be a whole number from 2 to {MAX_STEPS}, or 0 for none, not {}.", parse::quote(text)))
}

/// The result as text, for the page.
pub fn text(m: &Mixed) -> String {
    let mut out = format!("HEX    {}\nRGB    {}\nHSL    {}\nOKLCH  {}\nCSS    {}\n", m.hex, m.rgb, m.hsl, m.oklch, m.css);
    out += "\nMixed from\n";
    for c in &m.colors {
        out += &format!("{:>8}  {:<9}  {}\n", format!("{}%", round(c.percent, 2)), c.hex, c.color);
    }
    if !m.steps.is_empty() {
        out += &format!("\nSteps from {} to {}\n", m.colors[0].color, m.colors[1].color);
        for s in &m.steps {
            out += &format!("{:>8}  {}\n", format!("{}%", round(s.percent, 2)), s.hex);
        }
    }
    for n in &m.notes {
        out += &format!("\nNote: {n}\n");
    }
    out.trim_end().to_string()
}
