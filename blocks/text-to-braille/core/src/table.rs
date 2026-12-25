//! Print to braille tables: Unified English Braille (UEB), Rules of UEB, third edition 2024.
//! Section numbers refer to that book. All of it is tested against its Appendix 3.

const LETTERS: [&str; 26] = [
    "⠁", "⠃", "⠉", "⠙", "⠑", "⠋", "⠛", "⠓", "⠊", "⠚", "⠅", "⠇", "⠍", "⠝", "⠕", "⠏", "⠟", "⠗", "⠎", "⠞", "⠥", "⠧", "⠺", "⠭", "⠽", "⠵",
];

/// Digits are the letters j, a to i (6.1).
pub fn digit(c: char) -> Option<&'static str> {
    let value = c.to_digit(10)? as usize;
    Some(LETTERS[(value + 9) % 10])
}

/// A lowercase letter without accents (4.1, 4.4 to 4.6, 12).
pub fn letter(c: char) -> Option<&'static str> {
    if c.is_ascii_lowercase() {
        return Some(LETTERS[c as usize - 'a' as usize]);
    }
    Some(match c {
        'α' => "⠨⠁", 'β' => "⠨⠃", 'γ' => "⠨⠛", 'δ' => "⠨⠙", 'ε' => "⠨⠑", 'ζ' => "⠨⠵", 'η' => "⠨⠱", 'θ' => "⠨⠹",
        'ι' => "⠨⠊", 'κ' => "⠨⠅", 'λ' => "⠨⠇", 'μ' => "⠨⠍", 'ν' => "⠨⠝", 'ξ' => "⠨⠭", 'ο' => "⠨⠕", 'π' => "⠨⠏",
        'ρ' => "⠨⠗", 'σ' | 'ς' => "⠨⠎", 'τ' => "⠨⠞", 'υ' => "⠨⠥", 'φ' => "⠨⠋", 'χ' => "⠨⠯", 'ψ' => "⠨⠽", 'ω' => "⠨⠺",
        'ß' => "⠨⠮", 'ŋ' => "⠘⠝", 'ə' => "⠸⠢", 'þ' => "⠼⠮", 'ð' => "⠼⠫", 'ȝ' => "⠼⠽", 'ƿ' => "⠼⠺",
        _ => return None,
    })
}

/// Letters that Unicode does not split into a letter and an accent.
pub fn overlaid(c: char) -> Option<(char, char)> {
    const SOLIDUS: char = '\u{338}';
    const STROKE: char = '\u{336}';
    Some(match c {
        'ø' => ('o', SOLIDUS),
        'ł' => ('l', SOLIDUS),
        'đ' => ('d', STROKE),
        'ħ' => ('h', STROKE),
        'ŧ' => ('t', STROKE),
        'ɨ' => ('i', STROKE),
        'ƶ' => ('z', STROKE),
        _ => return None,
    })
}

/// An accent, written before its letter (4.2).
pub fn modifier(mark: char) -> Option<&'static str> {
    Some(match mark {
        '\u{300}' => "⠘⠡",
        '\u{301}' => "⠘⠌",
        '\u{302}' => "⠘⠩",
        '\u{303}' => "⠘⠻",
        '\u{304}' => "⠈⠤",
        '\u{306}' => "⠈⠬",
        '\u{308}' => "⠘⠒",
        '\u{30a}' => "⠘⠫",
        '\u{30c}' => "⠘⠬",
        '\u{327}' => "⠘⠯",
        '\u{336}' => "⠈⠒",
        '\u{338}' => "⠈⠡",
        _ => return None,
    })
}

/// For accents without a UEB sign: transcriber-defined modifiers (4.2).
pub const OWN_MODIFIERS: [&str; 3] = ["⠘⠸⠂", "⠘⠸⠆", "⠘⠸⠤"];
/// For symbols without a UEB sign: transcriber-defined print symbols (3.26).
pub const OWN_SYMBOLS: [&str; 7] = ["⠹", "⠼⠹", "⠈⠼⠹", "⠘⠼⠹", "⠸⠼⠹", "⠐⠼⠹", "⠨⠼⠹"];

/// Shapes need a terminator when something follows without a space (11.7).
pub fn shape(c: char) -> Option<&'static str> {
    Some(match c {
        '○' | '◯' => "⠫⠿",
        '□' => "⠫⠼⠙",
        '△' => "⠫⠼⠉",
        '●' => "⠸⠫⠿",
        '■' => "⠸⠫⠼⠙",
        '▲' => "⠸⠫⠼⠉",
        _ => return None,
    })
}

/// Everything that always has the same cells. Quotation marks, digits and letters are not here.
pub fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        // Punctuation (7)
        ',' => "⠂", ';' => "⠆", ':' => "⠒", '.' => "⠲", '…' => "⠲⠲⠲", '!' => "⠖", '?' => "⠦",
        '(' => "⠐⠣", ')' => "⠐⠜", '[' => "⠨⠣", ']' => "⠨⠜", '{' => "⠸⠣", '}' => "⠸⠜",
        '-' | '\u{2010}' | '\u{2011}' => "⠤", '–' | '—' | '\u{2012}' => "⠠⠤", '―' => "⠐⠠⠤", '_' => "⠨⠤",
        '/' | '\u{2044}' => "⠸⠌", '\\' => "⠸⠡", '«' => "⠸⠦", '»' => "⠸⠴", '¡' => "⠘⠰⠖", '¿' => "⠘⠰⠦",
        'ʼ' => "⠄", '′' => "⠶", '″' => "⠶⠶",
        // General symbols (3)
        '@' => "⠈⠁", '¢' => "⠈⠉", '€' => "⠈⠑", '₣' => "⠈⠋", '£' => "⠈⠇", '₦' => "⠈⠝", '$' => "⠈⠎", '¥' => "⠈⠽",
        '&' => "⠈⠯", '^' => "⠈⠢", '~' => "⠈⠔", '†' => "⠈⠠⠹", '‡' => "⠈⠠⠻", '©' => "⠘⠉", '°' => "⠘⠚", '¶' => "⠘⠏",
        '®' => "⠘⠗", '§' => "⠘⠎", '™' => "⠘⠞", '♀' => "⠘⠭", '♂' => "⠘⠽", '#' => "⠸⠹", '•' | '▪' => "⠸⠲", '〃' => "⠐⠂",
        '%' => "⠨⠴", '*' | '∗' => "⠐⠔", '♮' => "⠼⠡", '♭' => "⠼⠣", '♯' => "⠼⠩", '✓' | '✔' => "⠈⠩",
        '→' => "⠳⠕", '←' => "⠳⠪", '↑' => "⠳⠬", '↓' => "⠳⠩", '⇒' => "⠳⠶⠕", '⇐' => "⠳⠶⠪", '⇑' => "⠳⠶⠬", '⇓' => "⠳⠶⠩",
        '↖' => "⠳⠱", '↗' => "⠳⠎", '↘' => "⠳⠣", '↙' => "⠳⠜", '↵' => "⠳⠲⠩",
        '|' => "⠸⠳", '¦' => "⠨⠳", '`' => "⠨⠡",
        // Mathematics (3.17, 11)
        '+' => "⠐⠖", '−' => "⠐⠤", '×' => "⠐⠦", '÷' => "⠐⠌", '=' => "⠐⠶", '<' => "⠈⠣", '>' => "⠈⠜", '∶' => "⠒", '∷' => "⠒⠒",
        '⋅' | '·' | '∙' => "⠐⠲", '±' => "⠸⠖", '∓' => "⠸⠤", '≤' => "⠸⠈⠣", '≥' => "⠸⠈⠜", '≈' => "⠘⠔",
        '≃' => "⠸⠔", '≅' => "⠐⠸⠔", '≡' => "⠸⠿", '≪' => "⠨⠈⠣", '≫' => "⠨⠈⠜", '∝' => "⠸⠐⠶", '∞' => "⠼⠿", '√' => "⠐⠩",
        '∫' => "⠮", '∂' => "⠈⠙", '∇' => "⠘⠙", '∠' => "⠸⠪", '∥' => "⠼⠇", '⟂' | '⊥' => "⠼⠤", '∀' => "⠘⠁", '∃' => "⠘⠢",
        '∈' => "⠘⠑", '∋' => "⠈⠘⠑", '∅' => "⠈⠚", '⊂' => "⠘⠣", '⊃' => "⠘⠜", '⊆' => "⠸⠘⠣", '⊇' => "⠸⠘⠜", '∪' => "⠨⠖",
        '∩' => "⠨⠦", '∧' => "⠈⠦", '∨' => "⠈⠖", '¬' => "⠈⠹", '⇌' => "⠘⠸⠶", '∴' => "⠠⠡", '∵' => "⠈⠌",
        '∘' => "⠐⠴", '∮' => "⠈⠮", '∡' => "⠨⠸⠪", '∣' => "⠸⠳", '∼' => "⠈⠔", '≏' => "⠘⠐⠶", '≑' => "⠨⠐⠶", '⊊' => "⠨⠘⠣", '⊋' => "⠨⠘⠜",
        '⊢' | '⊦' => "⠸⠒", '⊣' => "⠈⠸⠒", '⊨' => "⠘⠸⠒", '⫤' => "⠨⠸⠒", '⊲' => "⠈⠸⠣", '⊳' => "⠈⠸⠜", '⊴' => "⠸⠸⠣", '⊵' => "⠸⠸⠜",
        '⊾' => "⠼⠸⠪", '⦀' => "⠼⠸⠇", '⟨' | '〈' => "⠈⠣", '⟩' | '〉' => "⠈⠜",
        '∑' => "⠠⠨⠎", '∏' => "⠠⠨⠏", '∆' => "⠠⠨⠙",
        // Accents that stand alone (4.2.6)
        '´' => "⠘⠌", '¨' => "⠘⠒", '¯' => "⠈⠤", '¸' => "⠘⠯", '˘' => "⠈⠬", '˚' => "⠘⠫", 'ˇ' => "⠘⠬", 'ˆ' => "⠘⠩", '˜' => "⠘⠻", 'ˋ' => "⠘⠡",
        _ => return None,
    })
}

/// Follows a sign that is crossed out: ≠ is = with a stroke through it.
pub const NOT: &str = "⠈⠱";

/// Raised and lowered characters, as the normal character.
pub fn superscript(c: char) -> Option<char> {
    pair("⁰0¹1²2³3⁴4⁵5⁶6⁷7⁸8⁹9⁺+⁻−⁼=⁽(⁾)ⁿnⁱiªaºo", c)
}

pub fn subscript(c: char) -> Option<char> {
    pair("₀0₁1₂2₃3₄4₅5₆6₇7₈8₉9₊+₋−₌=₍(₎)", c)
}

fn pair(pairs: &str, c: char) -> Option<char> {
    let mut chars = pairs.chars();
    while let Some(from) = chars.next() {
        let to = chars.next()?;
        if from == c {
            return Some(to);
        }
    }
    None
}

/// The character for each cell in North American Braille ASCII, in the order of U+2800 to U+283F.
const BRAILLE_ASCII: &[u8; 64] = b" A1B'K2L@CIF/MSP\"E3H9O6R^DJG>NTQ,*5<-U8V.%[$+X!&;:4\\0Z7(_?W]#Y)=";

pub fn braille_ascii(cell: char) -> char {
    BRAILLE_ASCII[(cell as usize) & 63] as char
}

pub fn dots(cell: char) -> String {
    let bits = cell as u32 & 63;
    (0..6).filter(|bit| bits & (1 << bit) != 0).map(|bit| char::from(b'1' + bit as u8)).collect()
}
