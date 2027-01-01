//! Unicode data: the UTS 46 mapping, scripts, and the derived property of IDNA 2008.
use icu_normalizer::uts46::Uts46MapperBorrowed;
use icu_normalizer::ComposingNormalizerBorrowed;
use icu_properties::props::{BidiClass, GeneralCategory, JoiningType, Script};
use icu_properties::{CodePointMapData, PropertyNamesLong};

/// What UTS 46 makes of a text: mapped and in NFC. U+FFFD stands for a character it refuses.
pub fn map(s: &str) -> String {
    Uts46MapperBorrowed::new().map_normalize(s.chars()).collect()
}

pub fn map_char(c: char) -> String {
    map(c.encode_utf8(&mut [0; 4]))
}

pub fn nfc(s: &str) -> String {
    ComposingNormalizerBorrowed::new_nfc().normalize(s).into_owned()
}

pub fn is_virama(c: char) -> bool {
    Uts46MapperBorrowed::new().is_virama(c)
}

pub fn category(c: char) -> GeneralCategory {
    CodePointMapData::<GeneralCategory>::new().get(c)
}

pub fn bidi(c: char) -> BidiClass {
    CodePointMapData::<BidiClass>::new().get(c)
}

pub fn joining(c: char) -> JoiningType {
    CodePointMapData::<JoiningType>::new().get(c)
}

pub fn is_mark(c: char) -> bool {
    use GeneralCategory as G;
    matches!(category(c), G::NonspacingMark | G::SpacingMark | G::EnclosingMark)
}

fn script(c: char) -> Script {
    CodePointMapData::<Script>::new().get(c)
}

fn script_name(s: Script) -> String {
    PropertyNamesLong::<Script>::new().get(s).unwrap_or("Unknown").replace('_', " ")
}

/// The script of a character, or None for Common and Inherited (digits, hyphens, accents, emoji).
pub fn own_script(c: char) -> Option<String> {
    let s = script(c);
    (s != Script::Common && s != Script::Inherited).then(|| script_name(s))
}

/// The scripts in a text, in order of first use; "Common" if no character belongs to one.
pub fn scripts(s: &str) -> Vec<String> {
    let mut found: Vec<Script> = Vec::new();
    for c in s.chars() {
        let sc = script(c);
        if sc != Script::Common && sc != Script::Inherited && !found.contains(&sc) {
            found.push(sc);
        }
    }
    if found.is_empty() && !s.is_empty() {
        found.push(Script::Common);
    }
    found.into_iter().map(script_name).collect()
}

/// The derived property of RFC 5892.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Property {
    Valid,
    ContextJ,
    ContextO,
    Disallowed,
    Unassigned,
}

/// RFC 5892, for a character that UTS 46 has already mapped. Section 2.2 (Unstable) is left out,
/// because the mapping removes those characters.
pub fn property(c: char) -> Property {
    use GeneralCategory as G;
    match c {
        // Section 2.6, exceptions.
        'ß' | 'ς' | '\u{6FD}' | '\u{6FE}' | '\u{F0B}' | '\u{3007}' => return Property::Valid,
        '\u{B7}' | '\u{375}' | '\u{5F3}' | '\u{5F4}' | '\u{30FB}' | '\u{660}'..='\u{669}' | '\u{6F0}'..='\u{6F9}' => {
            return Property::ContextO
        }
        '\u{640}' | '\u{7FA}' | '\u{302E}' | '\u{302F}' | '\u{3031}'..='\u{3035}' | '\u{303B}' => return Property::Disallowed,
        '\u{200C}' | '\u{200D}' => return Property::ContextJ,
        // Section 2.4, blocks for symbols and music.
        '\u{20D0}'..='\u{20FF}' | '\u{1D100}'..='\u{1D24F}' => return Property::Disallowed,
        // Section 2.9, conjoining Hangul Jamo.
        '\u{1100}'..='\u{11FF}' | '\u{A960}'..='\u{A97F}' | '\u{D7B0}'..='\u{D7FF}' => return Property::Disallowed,
        _ => {}
    }
    match category(c) {
        G::Unassigned => Property::Unassigned,
        G::LowercaseLetter | G::UppercaseLetter | G::OtherLetter | G::ModifierLetter | G::NonspacingMark | G::SpacingMark | G::DecimalNumber => {
            Property::Valid
        }
        _ => Property::Disallowed,
    }
}

/// Symbols of all kinds, which is where emoji are.
pub fn is_symbol(c: char) -> bool {
    use GeneralCategory as G;
    matches!(category(c), G::OtherSymbol | G::MathSymbol | G::CurrencySymbol | G::ModifierSymbol)
}

/// Control characters, private use and unassigned code points: a sign of decoded nonsense.
pub fn odd(c: char) -> bool {
    use GeneralCategory as G;
    matches!(category(c), G::Control | G::PrivateUse | G::Unassigned)
}

fn invisible(c: char) -> bool {
    use GeneralCategory as G;
    let empty = matches!(
        category(c),
        G::Control | G::Format | G::PrivateUse | G::Unassigned | G::SpaceSeparator | G::LineSeparator | G::ParagraphSeparator
    );
    empty || matches!(c, '\u{115F}' | '\u{1160}' | '\u{3164}' | '\u{FFA0}' | '\u{2800}' | '\u{FE00}'..='\u{FE0F}' | '\u{34F}')
}

/// One character for a message: "ü" (U+00FC), or only the code point if it cannot be seen.
pub fn show(c: char) -> String {
    match c {
        ' ' => "a space".into(),
        '\t' => "a tab".into(),
        c if c.is_ascii() && !c.is_ascii_control() => format!("\"{c}\""),
        c if invisible(c) => format!("the invisible or unassigned character U+{:04X}", c as u32),
        // A dotted circle carries a mark that stands alone.
        c if is_mark(c) => format!("\"\u{25CC}{c}\" (U+{:04X})", c as u32),
        c => format!("\"{c}\" (U+{:04X})", c as u32),
    }
}

/// A text for a message: in quotes, shortened, with invisible characters written as <U+200D>.
pub fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for (i, c) in s.chars().enumerate() {
        if i == 80 {
            out.push_str("...");
            break;
        }
        if c != ' ' && invisible(c) {
            out.push_str(&format!("<U+{:04X}>", c as u32));
        } else {
            out.push(c);
        }
    }
    out.push('"');
    out
}
