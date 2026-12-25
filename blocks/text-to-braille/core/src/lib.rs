//! text-to-braille core: print to uncontracted (Grade 1) Unified English Braille.
//!
//! The steps for each line: read the characters (`read`), decide what each quotation mark is
//! (`quotes`), place the capital signs (`caps`), write the cells (`write`), fold long lines
//! (`layout`). Section numbers in comments are those of the Rules of UEB, third edition 2024.
mod caps;
mod layout;
mod quotes;
mod read;
mod table;
#[cfg(test)]
mod tests;
mod write;

use serde::Serialize;

pub const MAX_CHARS: usize = 20_000;
pub const MIN_WIDTH: usize = 20;
pub const MAX_WIDTH: usize = 100;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Format {
    #[default]
    Unicode,
    Brf,
    Dots,
}

impl Format {
    pub fn parse(name: &str) -> Result<Self, String> {
        match name.trim().to_ascii_lowercase().as_str() {
            "" | "unicode" => Ok(Format::Unicode),
            "brf" => Ok(Format::Brf),
            "dots" => Ok(Format::Dots),
            other => Err(format!("Unknown format \"{}\". Use unicode, brf or dots.", other.chars().take(40).collect::<String>())),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub format: Format,
    /// Write the signs for capital letters.
    pub capitals: bool,
    /// Cells per line; 0 keeps the lines of the text.
    pub width: usize,
}

impl Default for Options {
    fn default() -> Self {
        Options { format: Format::Unicode, capitals: true, width: 0 }
    }
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Braille {
    pub braille: String,
    /// The indicators in the result that stand for no print character.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub signs: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

pub fn translate(text: &str, options: Options) -> Result<Braille, String> {
    let count = text.chars().count();
    if count > MAX_CHARS {
        return Err(format!("The text has {count} characters. The limit is {MAX_CHARS}. Translate it in parts."));
    }
    if options.width != 0 && !(MIN_WIDTH..=MAX_WIDTH).contains(&options.width) {
        return Err(format!("cells_per_line is {}. Use {MIN_WIDTH} to {MAX_WIDTH}, or 0 to keep the lines of the text.", options.width));
    }
    let text = text.replace("\r\n", "\n");
    let lines: Vec<&str> = text.split(['\n', '\r', '\u{b}', '\u{c}', '\u{85}', '\u{2028}', '\u{2029}']).collect();
    let mut reader = read::Reader::default();
    let atoms: Vec<Vec<read::Atom>> = lines.iter().enumerate().map(|(i, line)| reader.line(line, i + 1)).collect();
    reader.check()?;

    let mut quotes = quotes::Quotes::default();
    let mut writer = write::Writer::default();
    let mut result: Vec<String> = Vec::new();
    let mut split = false;
    for line in &atoms {
        let roles = quotes.line(line);
        let caps = if options.capitals { caps::mark(line, &roles) } else { vec![caps::Caps::default(); line.len()] };
        let words = writer.line(line, &roles, &caps);
        split |= layout::fold(&words, options.width, &mut result);
    }
    let blank = |line: &String| line.is_empty();
    let start = result.iter().take_while(|l| blank(l)).count();
    let end = result.len() - result[start..].iter().rev().take_while(|l| blank(l)).count();
    if start == end {
        return Err("Enter the text to translate into braille.".into());
    }

    let mut notes = reader.notes();
    notes.extend(writer.notes());
    if quotes.unclear {
        notes.push("A ' after s was read as the end of a quotation. If it is an apostrophe (the boys' room), put the quotation in double quotation marks instead.".into());
    }
    if quotes.inches {
        notes.push("A \" after a number inside a quotation was read as inches or seconds (⠠⠶), because another \" follows. Use curly quotation marks (“ ”) if it ends the quotation.".into());
    }
    if split {
        notes.push("A word is longer than a line and was divided. ⠐ at the end of a line means that it continues on the next line.".into());
    }
    let braille = layout::format(&result[start..end], options.format);
    Ok(Braille { braille, signs: writer.signs(split), notes })
}
