//! Data Matrix ECC 200 (ISO/IEC 16022) symbols from text, bytes or GS1 element strings.
//!
//! The `datamatrix` crate chooses the encodation schemes and adds the error correction.
//! This crate decides what the input means, picks the size, draws the image and says
//! what was written.
use datamatrix::{data::{decode_data, decode_str, utf8_to_latin1}, DataMatrix, Segment, SymbolList, SymbolSize};

mod ai_table;
mod gs1;
mod render;
mod trace;
#[cfg(test)]
mod tests;

pub use trace::Scheme;

/// Rows, columns, and the crate's name of the symbol: ISO/IEC 16022, table 7.
pub const SIZES: [(usize, usize, SymbolSize); 30] = {
    use SymbolSize::*;
    [
        (10, 10, Square10), (12, 12, Square12), (14, 14, Square14), (16, 16, Square16),
        (18, 18, Square18), (20, 20, Square20), (22, 22, Square22), (24, 24, Square24),
        (26, 26, Square26), (32, 32, Square32), (36, 36, Square36), (40, 40, Square40),
        (44, 44, Square44), (48, 48, Square48), (52, 52, Square52), (64, 64, Square64),
        (72, 72, Square72), (80, 80, Square80), (88, 88, Square88), (96, 96, Square96),
        (104, 104, Square104), (120, 120, Square120), (132, 132, Square132), (144, 144, Square144),
        (8, 18, Rect8x18), (8, 32, Rect8x32), (12, 26, Rect12x26), (12, 36, Rect12x36),
        (16, 36, Rect16x36), (16, 48, Rect16x48),
    ]
};

/// Values of `size` that let the tool choose.
pub const AUTO_SIZES: [&str; 3] = ["square", "rectangle", "smallest"];
pub const INPUT_TYPES: [&str; 4] = ["auto", "text", "gs1", "hex"];
pub const CHARSETS: [&str; 4] = ["auto", "latin1", "utf8_eci", "utf8"];
pub const FORMATS: [&str; 2] = ["svg", "png"];
pub const MAX_MODULE_SIZE: u32 = 40;
pub const MAX_QUIET_ZONE: u32 = 10;
/// Digits in the largest symbol; no input has more characters.
const MAX_BYTES: usize = 3116;
const LARGEST: &str = "The largest symbol, 144x144, holds 3116 digits, 2335 letters and digits (letters of one case) or 1556 bytes. Shorten the data or split it over several symbols";

#[derive(Debug, Clone)]
pub struct Options {
    pub input_type: String,
    pub charset: String,
    pub size: String,
    pub format: String,
    pub module_size: u32,
    pub quiet_zone: u32,
    pub dark_color: String,
    pub light_color: String,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            input_type: "auto".into(),
            charset: "auto".into(),
            size: "square".into(),
            format: "svg".into(),
            module_size: 10,
            quiet_zone: 2,
            dark_color: "#000000".into(),
            light_color: "#ffffff".into(),
        }
    }
}

#[derive(Debug)]
pub struct Output {
    pub image: Vec<u8>,
    pub mime: &'static str,
    pub filename: &'static str,
    pub report: String,
    pub rows: usize,
    pub cols: usize,
    /// Row by row from the top left, true is dark, without the quiet zone.
    pub modules: Vec<bool>,
    pub data_codewords: Vec<u8>,
    pub used: usize,
    pub schemes: Vec<(Scheme, usize)>,
}

fn choice<'a>(name: &str, value: &str, allowed: &[&'a str]) -> Result<&'a str, String> {
    let v = value.trim();
    allowed.iter().find(|a| a.eq_ignore_ascii_case(v)).copied().ok_or_else(|| {
        let shown: String = v.chars().take(30).collect();
        format!("{name}: {shown:?} is not one of {}.", allowed.join(", "))
    })
}

fn count(n: usize, one: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {one}s") }
}

/// What goes into the symbol.
struct Content {
    bytes: Vec<u8>,
    /// Parts of `bytes` with FNC1 before each of them; empty if there is no FNC1.
    gs1: Vec<Vec<u8>>,
    utf8_eci: bool,
    lines: Vec<String>,
    notes: Vec<String>,
}

fn parse_hex(data: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    for token in data.split(|c: char| c.is_whitespace() || matches!(c, ',' | ':' | ';' | '-')).filter(|t| !t.is_empty()) {
        let digits = token.strip_prefix("0x").or_else(|| token.strip_prefix("0X")).unwrap_or(token);
        let nibbles = digits.chars().map(|c| c.to_digit(16).ok_or(c)).collect::<Result<Vec<u32>, char>>();
        let nibbles = nibbles.map_err(|c| format!("hex: {c:?} is not a hex digit. Write bytes as 48 65 6C or 48656C, or choose input_type text."))?;
        if nibbles.len() % 2 == 1 || nibbles.is_empty() {
            let shown: String = token.chars().take(20).collect();
            return Err(format!("hex: {shown:?} has an odd number of digits. Write every byte with two digits, such as 04 and not 4."));
        }
        out.extend(nibbles.chunks(2).map(|p| (p[0] * 16 + p[1]) as u8));
    }
    if out.is_empty() {
        return Err("hex: there are no bytes. Write them as 48 65 6C or 48656C.".into());
    }
    Ok(out)
}

fn read_text(data: &str, charset: &str, explicit: bool) -> Result<Content, String> {
    let chars = data.chars().count();
    let special: Vec<char> = data.chars().filter(|c| !c.is_ascii()).collect();
    let name = |c: char| {
        if c.is_control() || c.is_whitespace() || matches!(u32::from(c), 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2064 | 0xFEFF | 0x0300..=0x036F) {
            format!("the invisible or combining character U+{:04X}", u32::from(c))
        } else {
            format!("{c} (U+{:04X})", u32::from(c))
        }
    };
    let latin1 = utf8_to_latin1(data);
    let (bytes, utf8_eci, written) = match (charset, latin1) {
        ("auto", _) | ("latin1", _) if special.is_empty() => (data.as_bytes().to_vec(), false, "ASCII characters only, the same in every charset"),
        ("auto" | "latin1", Some(b)) => (b, false, "written as Latin-1 (ISO/IEC 8859-1), the default of the standard, without ECI"),
        ("latin1", None) => {
            let bad = special.into_iter().find(|c| utf8_to_latin1(&c.to_string()).is_none()).unwrap_or('?');
            return Err(format!("charset latin1 has no {}. Use charset utf8_eci or utf8, or replace the character.", name(bad)));
        }
        ("utf8", _) => (data.as_bytes().to_vec(), false, "written as UTF-8 without ECI"),
        _ => (data.as_bytes().to_vec(), true, "written as UTF-8 with ECI 26, which tells the scanner the charset"),
    };
    let mut notes = Vec::new();
    if let Some(&first) = special.first() {
        let which = format!("{} outside ASCII, first {}", count(special.len(), "character"), name(first));
        notes.push(match (charset, utf8_eci) {
            ("utf8", _) => format!("{which}. Without ECI the standard says Latin-1, so scanners that follow it show other characters. charset utf8_eci states the charset."),
            (_, true) => format!("{which}. Some scanners do not support ECI and show other characters or nothing; test with yours."),
            _ => format!("{which}. Some phone apps take the bytes for UTF-8; if yours shows wrong characters, use charset utf8_eci."),
        });
    }
    let lines = data.trim_end_matches(['\n', '\r']).lines().count();
    if lines > 1 {
        notes.push(format!("the {lines} lines are in this one symbol, with the line breaks. For one symbol per line, run the tool once per line."));
    }
    if data.trim() != data {
        notes.push("spaces or line breaks at the start or end are encoded too. Remove them if they are not part of the data.".into());
    }
    if !explicit {
        let upper = data.to_ascii_uppercase();
        let marks = ["\\X1D", "\\U001D", "<GS>", "<RS>", "<EOT>", "{GS}", "{RS}", "[GS]", "FNC1", "␝"];
        let pairs: Vec<&str> = data.split_whitespace().collect();
        if let Some(m) = marks.iter().filter_map(|m| upper.find(m).map(|i| &data[i..i + m.len()])).next().or(data.contains("\\n").then_some("\\n")) {
            notes.push(format!("{m} is encoded as these {} characters, not as a control character. For control characters use input_type hex, for FNC1 use input_type gs1.", m.chars().count()));
        } else if data.contains('\u{1d}') {
            notes.push("the group separator (byte 29) is encoded as a character. This is not a GS1 symbol, which starts with FNC1; for that use input_type gs1.".into());
        } else if gs1::looks_like_plain(data) {
            notes.push("this looks like GS1 data without brackets and is encoded as plain text, without FNC1. For a GS1 symbol use input_type gs1 and write (01)... with brackets.".into());
        } else if data.starts_with("0x") || pairs.len() > 1 && pairs.iter().all(|p| p.len() == 2 && p.bytes().all(|b| b.is_ascii_hexdigit())) {
            notes.push("this looks like hex bytes and is encoded as the text you see. For the bytes themselves use input_type hex.".into());
        }
    }
    let lines = vec![format!("Content: text, {}, {}; {written}", count(chars, "character"), count(bytes.len(), "byte"))];
    Ok(Content { bytes, gs1: Vec::new(), utf8_eci, lines, notes })
}

fn read_gs1(data: &str) -> Result<Content, String> {
    let elements = gs1::parse(data)?;
    // FNC1 opens the symbol and ends every element without a predefined length, except the last.
    let mut parts: Vec<Vec<u8>> = vec![Vec::new()];
    for (i, e) in elements.iter().enumerate() {
        if i > 0 && !elements[i - 1].predefined {
            parts.push(Vec::new());
        }
        if let Some(p) = parts.last_mut() {
            p.extend([e.ai.as_bytes(), e.value.as_bytes()].concat());
        }
    }
    let shown: String = parts.iter().map(|p| format!("<FNC1>{}", String::from_utf8_lossy(p))).collect();
    let list: Vec<String> = elements.iter().map(|e| format!("({}) {}", e.ai, e.value)).collect();
    Ok(Content {
        bytes: parts.join(&0x1d),
        gs1: parts,
        utf8_eci: false,
        lines: vec![format!("Content: GS1, {}: {}", count(elements.len(), "element"), list.join(", ")), format!("Written as: {shown}")],
        notes: Vec::new(),
    })
}

fn read(data: &str, input_type: &str, charset: &str) -> Result<Content, String> {
    if data.is_empty() {
        return Err("data is empty. Give the text to encode.".into());
    }
    let mut content = match input_type {
        "gs1" => read_gs1(data)?,
        "hex" => {
            let bytes = parse_hex(data)?;
            let lines = vec![format!("Content: {} from hex, written as they are, without ECI", count(bytes.len(), "byte"))];
            Content { bytes, gs1: Vec::new(), utf8_eci: false, lines, notes: Vec::new() }
        }
        _ => {
            if input_type == "auto" && gs1::looks_like(data) {
                return Err("This looks like GS1 data, and the brackets can mean two things. Use input_type gs1 for a GS1 DataMatrix (with FNC1, brackets not encoded), or input_type text to encode the brackets as characters.".into());
            }
            return read_text(data, charset, input_type == "text");
        }
    };
    if charset != "auto" {
        content.notes.push(format!("charset {charset} is not used: it is only for text."));
    }
    Ok(content)
}

fn encode(content: &Content, sizes: &[(usize, usize, SymbolSize)]) -> Option<DataMatrix> {
    let mut segments: Vec<Segment> = Vec::new();
    if content.utf8_eci {
        segments.push(Segment::Eci(26));
    }
    if content.gs1.is_empty() {
        segments.push(Segment::Data(&content.bytes));
    }
    for part in &content.gs1 {
        segments.extend([Segment::Fnc1, Segment::Data(part)]);
    }
    DataMatrix::encode_segments(&segments, SymbolList::with_whitelist(sizes.iter().map(|s| s.2))).ok()
}

fn dims(code: &DataMatrix) -> (usize, usize) {
    SIZES.iter().find(|s| s.2 == code.size).map_or((0, 0), |s| (s.0, s.1))
}

fn choose_size(content: &Content, size: &str) -> Result<DataMatrix, String> {
    let (squares, rects) = SIZES.split_at(24);
    let too_long = || format!("The data is too long: {}. {LARGEST}.", count(content.bytes.len(), "byte"));
    if content.bytes.len() > MAX_BYTES {
        return Err(too_long());
    }
    let wanted = size.trim().to_lowercase().replace(['×', '*'], "x").replace(' ', "");
    let square = || encode(content, squares).ok_or_else(too_long);
    match wanted.as_str() {
        "square" | "auto" | "" => return square(),
        "rectangle" => {
            return match encode(content, rects) {
                Some(code) => Ok(code),
                None => {
                    let (r, c) = dims(&square()?);
                    Err(format!("The data does not fit in the largest rectangle, 16x48 (49 data codewords). Use size square, which needs {r}x{c}, or shorten the data."))
                }
            }
        }
        "smallest" => {
            let square = square()?;
            let area = |c: &DataMatrix| dims(c).0 * dims(c).1;
            return Ok(encode(content, rects).filter(|r| area(r) < area(&square)).unwrap_or(square));
        }
        _ => {}
    }
    let Some(fixed) = SIZES.iter().find(|(r, c, _)| wanted == format!("{r}x{c}")) else {
        let shown: String = size.trim().chars().take(30).collect();
        let turned = SIZES.iter().find(|(r, c, _)| wanted == format!("{c}x{r}"));
        let hint = match (turned, wanted.parse::<usize>()) {
            (Some((r, c, _)), _) => format!(" Sizes are rows x columns, so write {r}x{c}; turn the image to get an upright symbol."),
            (None, Ok(n)) if squares.iter().any(|s| s.0 == n) => format!(" Write {n}x{n}."),
            _ => String::new(),
        };
        let list: Vec<String> = SIZES.iter().map(|(r, c, _)| format!("{r}x{c}")).collect();
        return Err(format!("size: {shown:?} is not a Data Matrix size.{hint} Use square, rectangle, smallest or one of {}.", list.join(", ")));
    };
    encode(content, std::slice::from_ref(fixed)).map_or_else(
        || {
            let (r, c) = dims(&square()?);
            let mut fits = format!("{r}x{c}");
            if let Some(rect) = encode(content, rects) {
                let (r, c) = dims(&rect);
                fits += &format!(" or, as a rectangle, {r}x{c}");
            }
            Err(format!("The data does not fit in {}x{}. The smallest size that holds it is {fits}.", fixed.0, fixed.1))
        },
        Ok,
    )
}

pub fn generate(data: &str, o: &Options) -> Result<Output, String> {
    let input_type = choice("input_type", &o.input_type, &INPUT_TYPES)?;
    let charset = choice("charset", &o.charset, &CHARSETS)?;
    let format = choice("format", &o.format, &FORMATS)?;
    if !(1..=MAX_MODULE_SIZE).contains(&o.module_size) {
        return Err(format!("module_size must be a whole number from 1 to {MAX_MODULE_SIZE} pixels."));
    }
    if o.quiet_zone > MAX_QUIET_ZONE {
        return Err(format!("quiet_zone must be a whole number from 0 to {MAX_QUIET_ZONE} modules."));
    }
    let dark = render::parse_color(&o.dark_color, "dark_color")?;
    let transparent = o.light_color.trim().eq_ignore_ascii_case("transparent");
    let light = if transparent { None } else { Some(render::parse_color(&o.light_color, "light_color")?) };

    let mut content = read(data, input_type, charset)?;
    let code = choose_size(&content, &o.size)?;
    let read_back = if content.utf8_eci {
        decode_str(code.data_codewords()).map(String::into_bytes)
    } else {
        decode_data(code.data_codewords())
    };
    if read_back.as_deref() != Ok(&content.bytes[..]) {
        return Err("internal check failed: the symbol does not decode to the input. Please report this input.".into());
    }
    let (rows, cols) = dims(&code);
    let modules = code.bitmap().bits().to_vec();
    let (schemes, used) = trace::trace(code.data_codewords());
    let capacity = code.data_codewords().len();

    let notes = &mut content.notes;
    if rows == 144 {
        notes.push("encoders disagree on the order of the error correction in 144x144. This symbol follows ISO/IEC 16022; some scanners expect the other order. Test it, or split the data to stay at 132x132.".into());
    }
    if o.quiet_zone == 0 {
        notes.push("there is no quiet zone. The standard requires a light margin of at least 1 module on all sides; leave it around the symbol yourself.".into());
    }
    let (ld, ll) = (render::luminance(dark), render::luminance(light.unwrap_or([255; 3])));
    let contrast = (ld.max(ll) + 0.05) / (ld.min(ll) + 0.05);
    if contrast < 1.5 {
        return Err("dark_color and light_color are almost the same, so no scanner could read the symbol. Use a dark colour on a light one.".into());
    }
    if ld > ll {
        notes.push("the modules are lighter than the background. The standard allows this, but not every scanner reads it.".into());
    }
    if contrast < 4.5 {
        notes.push(format!("the contrast between the colours is low ({contrast:.1} to 1); scanners may fail."));
    }
    if transparent {
        notes.push("the background is transparent; put the symbol on a light surface.".into());
    }

    let grid = render::Grid { modules: &modules, cols, quiet: o.quiet_zone as usize, scale: o.module_size as usize, dark, light };
    let (w, h) = grid.size();
    let (image, mime, filename) = if format == "png" {
        (grid.png()?, "image/png", "datamatrix.png")
    } else {
        (grid.svg().into_bytes(), "image/svg+xml", "datamatrix.svg")
    };

    let kind = if content.gs1.is_empty() { "Data Matrix" } else { "GS1 DataMatrix" };
    let mut lines = vec![format!("{kind} ECC 200, {rows}x{cols} modules (rows x columns)")];
    lines.append(&mut content.lines);
    lines.push(format!("Encodation: {}", describe(&schemes)));
    let free = capacity - used;
    lines.push(match free {
        0 => format!("Capacity: all {capacity} data codewords used, none left"),
        _ => format!("Capacity: {used} of {capacity} data codewords used, {free} left: room for at least {} or {}", count(free * 2, "more digit"), count(free, "more ASCII character")),
    });
    let px = o.module_size as usize;
    lines.push(format!("Image: {}, {} x {} pixels (width x height), {px} per module, quiet zone {}", format.to_uppercase(), w * px, h * px, count(grid.quiet, "module")));
    lines.extend(content.notes.iter().map(|n| format!("Note: {n}")));
    Ok(Output { image, mime, filename, report: lines.join("\n"), rows, cols, modules, data_codewords: code.data_codewords().to_vec(), used, schemes })
}

fn describe(schemes: &[(Scheme, usize)]) -> String {
    if schemes.len() <= 6 {
        return schemes.iter().map(|(s, n)| format!("{} ({})", s.name(), count(*n, "codeword"))).collect::<Vec<_>>().join(", then ");
    }
    let mut totals: Vec<(Scheme, usize)> = Vec::new();
    for (s, n) in schemes {
        match totals.iter_mut().find(|t| t.0 == *s) {
            Some(t) => t.1 += n,
            None => totals.push((*s, *n)),
        }
    }
    let list: Vec<String> = totals.iter().map(|(s, n)| format!("{} ({})", s.name(), count(*n, "codeword"))).collect();
    format!("{}, in {} sections", list.join(", "), schemes.len())
}
