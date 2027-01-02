//! Reads one offer: a price, an amount and what stands between them.
use gizza_ai_number_text::shorten;
use num_rational::BigRational;
use num_traits::One;

use crate::number::{self, MAX_MULTIPLIER};
use crate::units::{self, Currency, Kind, Money, System, Unit};

pub const MAX_NAME: usize = 40;

pub const EXAMPLE: &str = "Write for example \"500 g for 2.49\", \"6 x 330 ml for 4.50\" or \"3 for 5.00\".";

pub struct Offer {
    pub name: Option<String>,
    /// How the amount was read: `6 × 330 ml`.
    pub amount: String,
    pub price: BigRational,
    pub currency: Option<Currency>,
    /// A price in ¢, which belongs to a currency that has cents.
    pub cent: bool,
    pub kind: Kind,
    pub system: System,
    /// A pint, quart or gallon without US or UK.
    pub large_assumed_us: Option<String>,
    /// Grams, millilitres or pieces in total.
    pub total: BigRational,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(String),
    /// In lower case.
    Word(String),
    Sign(char),
}

struct Spaced {
    token: Token,
    space_before: bool,
}

/// Numbers, words and single signs. Nothing is dropped except spaces.
fn tokens(line: &str) -> Vec<Spaced> {
    let chars: Vec<char> = line.chars().collect();
    let mut out: Vec<Spaced> = Vec::new();
    let (mut i, mut space) = (0, false);
    while i < chars.len() {
        let c = chars[i];
        let start = i;
        let digit_at = |k: usize| chars.get(k).is_some_and(char::is_ascii_digit);
        let token = if c.is_whitespace() {
            i += 1;
            space = true;
            continue;
        } else if c.is_ascii_digit() || (c == '.' && digit_at(i + 1)) {
            i += 1;
            while digit_at(i) || (matches!(chars.get(i), Some('.' | ',' | '\'' | '’')) && digit_at(i + 1)) {
                i += 1;
            }
            Token::Number(chars[start..i].iter().collect())
        } else if c.is_alphabetic() {
            while chars.get(i).is_some_and(|c| c.is_alphabetic()) {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect::<String>().to_lowercase();
            if chars.get(i) == Some(&'$') && units::money(&format!("{word}$")).is_some() {
                i += 1;
                Token::Word(format!("{word}$"))
            } else {
                Token::Word(word)
            }
        } else {
            i += 1;
            Token::Sign(c)
        };
        out.push(Spaced { token, space_before: space });
        space = false;
    }
    out
}

pub fn uses_decimal_comma(line: &str) -> bool {
    tokens(line).iter().any(|t| matches!(&t.token, Token::Number(n) if number::has_decimal_comma(n)))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Separator {
    Space,
    For,
    At,
    /// `per` or `/`
    Per,
    Dash { tight: bool },
    Mark,
}

#[derive(Clone)]
struct Price {
    /// Without a currency sign it is not yet sure that it is a price.
    money: Option<Money>,
    number: String,
    each: bool,
}

#[derive(Clone)]
struct Amount {
    factors: Vec<String>,
    /// None in `2.49 / kg`
    number: Option<String>,
    unit: Unit,
    notes: Vec<String>,
}

#[derive(Clone)]
enum Part {
    Price(Price),
    Amount(Amount),
}

struct Parser {
    tokens: Vec<Spaced>,
    at: usize,
}

impl Parser {
    fn token(&self, i: usize) -> Option<&Token> {
        self.tokens.get(i).map(|t| &t.token)
    }

    fn word(&self, i: usize) -> &str {
        match self.token(i) {
            Some(Token::Word(w)) => w,
            _ => "",
        }
    }

    fn number(&self, i: usize) -> Option<String> {
        match self.token(i) {
            Some(Token::Number(n)) => Some(n.clone()),
            _ => None,
        }
    }

    fn is_sign(&self, i: usize, signs: &str) -> bool {
        matches!(self.token(i), Some(Token::Sign(c)) if signs.contains(*c))
    }

    fn is_times(&self, i: usize) -> bool {
        self.word(i) == "x" || self.is_sign(i, "×*✕")
    }

    fn money(&self, i: usize) -> Option<Money> {
        match self.token(i)? {
            Token::Word(w) => units::money(w),
            Token::Sign(c) => units::money(c.encode_utf8(&mut [0; 4])),
            Token::Number(_) => None,
        }
    }

    /// The unit at this place and the place after it. Points in `fl. oz.` belong to it.
    fn unit(&self, mut i: usize) -> Option<(Unit, usize)> {
        let (mut words, mut ends) = (Vec::new(), Vec::new());
        while words.len() < 4 {
            let word = self.word(i);
            if word.is_empty() {
                break;
            }
            words.push(word);
            i += 1;
            if self.is_sign(i, ".") {
                i += 1;
            }
            ends.push(i);
        }
        let (unit, used) = units::read_unit(&words)?;
        Some((unit, ends[used - 1]))
    }

    /// `pack` or `-pack` after a number: 6 pack.
    fn pack(&self, i: usize) -> Option<usize> {
        let i = if self.is_sign(i, "-") { i + 1 } else { i };
        matches!(self.word(i), "pack" | "pk").then_some(i + 1)
    }

    fn separator(&mut self) -> Option<Separator> {
        let i = self.at;
        let found = match self.token(i)? {
            Token::Word(w) => match w.as_str() {
                "for" => Separator::For,
                "at" => Separator::At,
                "per" => Separator::Per,
                _ => return None,
            },
            Token::Sign('@') => Separator::At,
            Token::Sign('/') => Separator::Per,
            Token::Sign(',' | ':' | '=' | '|' | TAB) => Separator::Mark,
            Token::Sign('-' | '–' | '—' | '−') => {
                let space_after = self.tokens.get(i + 1).is_some_and(|t| t.space_before);
                Separator::Dash { tight: !(self.tokens[i].space_before && space_after) }
            }
            _ => return None,
        };
        self.at += 1;
        Some(found)
    }

    fn part(&mut self, after_per: bool) -> Result<Part, String> {
        let i = self.at;
        if let (Some(money), Some(number)) = (self.money(i), self.number(i + 1)) {
            if let Some(second) = self.money(i + 2) {
                // $2.49 USD is fine, $0.99¢ is not.
                let same = matches!((money, second), (Money::Main(a), Money::Main(b)) if a.merge(b).is_some());
                if !same {
                    return Err("There are two different currency signs at one price. Keep one, such as $0.99 or 99¢.".into());
                }
                self.at = i + 3;
                return Ok(self.price(second, number));
            }
            self.at = i + 2;
            return Ok(self.price(money, number));
        }
        if after_per {
            if self.each() {
                return Ok(Part::Amount(Amount { factors: vec![], number: None, unit: units::count_unit(0), notes: vec![] }));
            }
            if let Some((unit, end)) = self.unit(i) {
                self.at = end;
                return Ok(Part::Amount(Amount { factors: vec![], number: None, unit, notes: vec![] }));
            }
        }
        let Some(mut number) = self.number(i) else { return Err(self.unknown()) };
        self.at = i + 1;
        if let Some(money) = self.money(self.at) {
            self.at += 1;
            return Ok(self.price(money, number));
        }
        // 2 x 6 cans of 330 ml: everything before the last number is a multiplier.
        let mut factors = Vec::new();
        while let Some(next) = self.factor_end(self.at) {
            factors.push(number);
            number = self.number(next).unwrap_or_default();
            self.at = next + 1;
        }
        let mut notes = Vec::new();
        let (mut unit, end) = match (self.pack(self.at), self.unit(self.at)) {
            (Some(end), _) if number != "1" => {
                notes.push(format!("\"{number} pack\" was read as {number} pieces in one pack. For {number} separate packs, write \"{number} packs\"."));
                (units::count_unit(0), end)
            }
            (_, Some(found)) => found,
            _ if factors.is_empty() => {
                let each = self.each();
                return Ok(Part::Price(Price { money: None, number, each }));
            }
            _ => return Err(format!("{number} has no unit that is known. Write it after the number, such as 6 x 330 ml.")),
        };
        self.at = end;
        if unit.is_dozen() {
            let Kind::Count(thing) = unit.kind else { return Err(self.unknown()) };
            let dozens = number::count(&number, number::MAX_NUMBER / 12)?;
            number = (dozens * BigRational::from_integer(12.into())).to_string();
            unit = units::count_unit(thing);
        }
        // 500 g x 3, or 330 ml x 6 cans
        if self.is_times(self.at) {
            if let Some(n) = self.number(self.at + 1) {
                factors.push(n);
                self.at += 2;
            }
        }
        if !matches!(unit.kind, Kind::Count(_)) {
            if let Some(plural) = units::container(self.word(self.at)) {
                // 330 ml cans: without a multiplier it is not clear how many.
                if plural && factors.is_empty() {
                    return Err(format!("It is not clear how many {} there are. Write for example 6 x 330 ml.", self.word(self.at)));
                }
                self.at += 1;
            }
        }
        Ok(Part::Amount(Amount { factors, number: Some(number), unit, notes }))
    }

    /// Where the next number is, if a multiplier ends here: `x`, `cans x`, `packs of`, `pack`.
    fn factor_end(&self, i: usize) -> Option<usize> {
        let noun = match self.pack(i) {
            Some(end) => Some(end),
            None => units::counted(self.word(i)).map(|_| i + 1),
        };
        let end = match noun {
            Some(end) if self.word(end) == "of" || self.is_times(end) => end + 1,
            Some(end) if self.pack(i).is_some() => end,
            None if self.is_times(i) => i + 1,
            _ => return None,
        };
        // 12 rolls x 3 has its multiplier at the end.
        let has_unit = || self.unit(end + 1).is_some() || self.pack(end + 1).is_some() || self.factor_end(end + 1).is_some();
        (self.number(end).is_some() && (noun.is_none() || has_unit())).then_some(end)
    }

    fn each(&mut self) -> bool {
        let each = matches!(self.word(self.at), "each" | "ea");
        if each {
            self.at += 1;
            if self.is_sign(self.at, ".") {
                self.at += 1;
            }
        }
        each
    }

    fn price(&mut self, money: Money, number: String) -> Part {
        let each = self.each();
        Part::Price(Price { money: Some(money), number, each })
    }

    fn unknown(&self) -> String {
        match self.token(self.at) {
            None => format!("Something is missing at the end. {EXAMPLE}"),
            Some(Token::Number(n)) => format!("The number {n} is not expected there. {EXAMPLE}"),
            Some(Token::Sign(c)) if "½¼¾⅓⅔⅛".contains(*c) => "Write a fraction as a decimal number, such as 0.5 lb.".into(),
            Some(Token::Sign('(' | ')' | '[' | ']')) => "Text in brackets is not read. Leave it out.".into(),
            Some(Token::Sign(c)) => format!("The sign \"{c}\" is not expected there. {EXAMPLE}"),
            Some(Token::Word(w)) => match w.as_str() {
                "free" | "get" | "off" | "save" => "Discounts are not calculated. Write what you get and what you pay in total, such as \"3 x 500 g for 5.00\".".into(),
                "gr" => "\"gr\" can be grams or grains. Write g for grams.".into(),
                "vs" | "versus" | "or" | "and" | "against" => format!("\"{w}\" cannot stand between two offers. Write each offer on its own line, or put a semicolon between them."),
                _ => format!(
                    "\"{}\" is not known there. Units: g, kg, oz, lb, ml, cl, L, fl oz, pint, gallon, pieces, rolls, sheets and similar. Put a product name in front, with a colon: \"Brand A: 500 g for 2.49\".",
                    shorten(w, 30)
                ),
            },
        }
    }
}

/// A tab is a separator, not just a space. Text in a tab's place cannot be typed.
const TAB: char = '\u{241f}';

/// A price that cannot be something else: with a currency sign or with cents.
fn is_marked(p: &Price) -> bool {
    p.money.is_some() || p.number.rsplit_once(['.', ',']).is_some_and(|(_, d)| d.len() == 2)
}

/// An offer without a name.
fn offer(line: &str, decimal_comma: bool) -> Result<Offer, String> {
    let mut p = Parser { tokens: tokens(line), at: 0 };
    let (mut parts, mut separators): (Vec<Part>, Vec<Separator>) = (Vec::new(), Vec::new());
    while p.at < p.tokens.len() {
        let separator = p.separator();
        if let Some(Separator::Dash { .. }) = separator {
            if parts.is_empty() {
                return Err("It starts with a minus sign. Prices and amounts must be above zero.".into());
            }
        }
        if separator.is_some() && p.is_sign(p.at, "-–−") {
            return Err("There is a minus sign after a separator. Prices and amounts must be above zero.".into());
        }
        if parts.is_empty() && separator.is_some() {
            p.at = 0;
            return Err(p.unknown());
        }
        let part = p.part(separator == Some(Separator::Per))?;
        if !parts.is_empty() {
            separators.push(separator.unwrap_or(Separator::Space));
        }
        parts.push(part);
    }
    let bare = |p: &Price| p.money.is_none() && !p.each;
    match (parts.as_slice(), separators.as_slice()) {
        ([], _) => Err(format!("There is nothing to read. {EXAMPLE}")),
        ([Part::Price(price)], _) if price.each => {
            let one = Amount { factors: vec![], number: None, unit: units::count_unit(0), notes: vec![] };
            finish(one, price, None, Separator::Space, decimal_comma)
        }
        ([Part::Price(price)], _) if price.money.is_none() => Err(format!("There is only the number {}. An offer needs a price and an amount. {EXAMPLE}", price.number)),
        ([Part::Price(_)], _) => Err(format!("There is a price but no amount. {EXAMPLE}")),
        ([Part::Amount(_)], _) => Err(format!("There is an amount but no price. {EXAMPLE} A currency sign is optional.")),
        // 3 for 5.00, $5 for 3, 2/$5
        ([Part::Price(a), Part::Price(b)], [s]) => {
            let (count, price) = match s {
                Separator::For if bare(a) => (a, b),
                Separator::For if bare(b) => (b, a),
                Separator::Per if bare(a) && b.money.is_some() => (a, b),
                _ => {
                    return Err(format!("It is not clear which of {} and {} is the amount. Write its unit, such as 500 g, or for a number of pieces \"3 for 5.00\".", a.number, b.number));
                }
            };
            if price.each {
                return Err("It is not clear what \"each\" belongs to. Write only the price of one, such as \"0.25 each\", or the total, such as \"12 for 3.00\".".into());
            }
            let mut amount = Amount { factors: vec![], number: Some(count.number.clone()), unit: units::count_unit(0), notes: vec![] };
            amount.notes.push("A number without a unit, as in \"3 for 5.00\", was counted as pieces. If it is a weight or a volume, write the unit.".into());
            finish(amount, price, None, *s, decimal_comma)
        }
        ([Part::Amount(amount), Part::Price(price)], [s]) => {
            if *s == Separator::Per {
                return Err(format!("With / or \"per\", write the price first, such as \"2.49 per kg\". For the price of the whole amount, write \"for\". {EXAMPLE}"));
            }
            if matches!(s, Separator::Dash { tight: true }) && !is_marked(price) {
                return Err(format!("The dash before {} is not clear. {EXAMPLE}", price.number));
            }
            finish(amount.clone(), price, None, *s, decimal_comma)
        }
        ([Part::Price(price), Part::Amount(amount)], [s]) => {
            // 2 500 g, 2-5 kg and 1/2 lb are not a price and an amount.
            let clear = match s {
                Separator::Space | Separator::Dash { .. } => is_marked(price),
                Separator::Per => is_marked(price) || amount.number.is_none(),
                _ => true,
            };
            if !clear {
                return Err(format!("It is not clear if {} is the price or part of the amount. Write for example \"500 g for 2.49\". Write thousands without a space (1500 g), halves as 0.5 and a multiplier as 2 x 500 g.", price.number));
            }
            finish(amount.clone(), price, None, *s, decimal_comma)
        }
        // 500 g, 3 for 5.00
        ([Part::Amount(amount), Part::Price(n), Part::Price(price)], [s, Separator::For]) if bare(n) && *s != Separator::Per && !price.each => {
            finish(amount.clone(), price, Some(&n.number), Separator::For, decimal_comma)
        }
        ([Part::Price(n), Part::Price(price), Part::Amount(amount)], [Separator::For, s]) if bare(n) && !price.each && *s != Separator::Per && amount.number.is_some() && (*s != Separator::Space || is_marked(price)) => {
            finish(amount.clone(), price, Some(&n.number), Separator::For, decimal_comma)
        }
        ([Part::Price(a), ..], [Separator::Per, ..]) if !is_marked(a) => {
            Err(format!("It is not clear what {}/ means. Write a fraction as a decimal number, such as 0.5 lb, and a shelf price with a unit after the /, such as \"2.49/kg\".", a.number))
        }
        _ => {
            let prices = parts.iter().filter(|p| matches!(p, Part::Price(_))).count();
            let what = match prices {
                0 => "There are two amounts but no price. Write one amount, such as 20 oz for 1 lb 4 oz. \"pounds\" and \"ct\" are read as amounts: for money, write £ or ¢.",
                1 => "There is more than one amount. Write one, such as 20 oz for 1 lb 4 oz, and leave out the same amount in another unit.",
                _ => "There are more numbers than one price and one amount. Write each offer on its own line, or put a semicolon between two offers, and write thousands without a space.",
            };
            Err(format!("{what} {EXAMPLE}"))
        }
    }
}

fn finish(amount: Amount, price: &Price, packs: Option<&str>, separator: Separator, decimal_comma: bool) -> Result<Offer, String> {
    let unit = amount.unit;
    let mut notes = amount.notes;
    let mut multiplier = BigRational::one();
    let mut shown = String::new();
    let factors: Vec<&str> = packs.into_iter().chain(amount.factors.iter().map(String::as_str)).collect();
    if factors.len() > 3 {
        return Err("There are more than 3 multipliers. Multiply some of them first.".into());
    }
    for factor in &factors {
        let n = number::count(factor, MAX_MULTIPLIER)?;
        shown += &format!("{n} × ");
        multiplier *= n;
    }
    let quantity = match &amount.number {
        None => BigRational::one(),
        Some(token) => {
            let read = number::quantity(token, &unit)?;
            notes.extend(read.note);
            read.value
        }
    };
    let name = if quantity.is_one() { unit.one } else { unit.many };
    shown += &format!("{} {name}", number::all_decimals(&quantity, 0));

    let counted = matches!(unit.kind, Kind::Count(_));
    let several = !factors.is_empty() || (counted && !quantity.is_one());
    if price.each && factors.is_empty() && amount.number.is_some() {
        return Err("\"each\" needs a multiplier, such as \"6 x 330 ml, 0.75 each\". Write the total price instead, or for one piece only \"0.75 each\".".into());
    }
    if separator == Separator::At && several && !price.each {
        return Err(format!("With @ or \"at\" it is not clear if the price is for one or for all. Write \"{shown} for\" and the total price{}.", if factors.is_empty() { "" } else { ", or write \"each\" after the price of one" }));
    }
    if separator == Separator::At && !several {
        let larger = match unit.one {
            "mg" | "g" => "kg",
            "ml" | "cl" => "L",
            name => name,
        };
        notes.push(format!("The price after @ or \"at\" was taken for the whole amount. If it is the price per {larger}, write it like \"2.49 per {larger}\"."));
    }
    if !factors.is_empty() && packs.is_none() && !price.each {
        notes.push("The price after a multiplier, as in \"6 x 330 ml for 4.50\", was taken for all of them together. If it is the price of one, write \"each\" after it.".into());
    }
    match (unit.kind, unit.system) {
        (Kind::Weight, _) if unit.one == "oz" => notes.push("\"oz\" was read as ounces of weight. For a drink or another liquid, write \"fl oz\".".into()),
        (_, System::AssumedUs) => notes.push("Fluid ounces, pints, quarts and gallons without \"UK\" were read as US ones (1 US fl oz = 29.57 ml, 1 US pint = 473 ml). UK ones differ: write \"UK fl oz\" or \"UK pint\".".into()),
        _ => {}
    }

    let read = number::price(&price.number, decimal_comma)?;
    notes.extend(read.note);
    let mut value = read.value;
    let (currency, cent) = match price.money {
        None => (None, false),
        Some(Money::Main(c)) => (Some(c), false),
        Some(Money::Cent) => (None, true),
        Some(Money::Pence) => (Some(units::POUND), true),
    };
    if cent {
        if value < BigRational::one() {
            notes.push(format!("The price {} with ¢ or p was read as less than one cent or penny. If you mean {0} of the main currency, leave out the ¢ or p.", price.number));
        }
        value /= BigRational::from_integer(100.into());
    }
    if price.each {
        value *= &multiplier;
    }
    let total = multiplier * quantity * unit.factor();
    // 1 mg, or a microlitre
    if total < BigRational::new(1.into(), 1000.into()) {
        return Err(format!("{shown} is too small. The smallest amount is 0.001 g or 0.001 ml."));
    }
    Ok(Offer {
        name: None,
        amount: shown,
        price: value,
        currency,
        cent: price.money == Some(Money::Cent),
        kind: unit.kind,
        system: unit.system,
        large_assumed_us: (unit.system == System::AssumedUs && !unit.one.contains("oz")).then(|| unit.one.replace("US ", "")),
        total,
        notes,
    })
}

/// A name must not hide a part of the offer, such as a size, a price or a discount.
fn is_name(text: &str, strict: bool) -> bool {
    if !text.chars().any(char::is_alphabetic) || text.chars().any(char::is_control) {
        return false;
    }
    let p = Parser { tokens: tokens(text), at: 0 };
    (0..p.tokens.len()).all(|i| match &p.tokens[i].token {
        Token::Number(n) => {
            let glued = p.tokens.get(i + 1).is_some_and(|t| !t.space_before && matches!(t.token, Token::Word(_)));
            !strict && n.bytes().all(|b| b.is_ascii_digit()) && (i > 0 || glued) && p.unit(i + 1).is_none() && p.pack(i + 1).is_none() && p.money(i + 1).is_none() && !p.is_times(i + 1) && !(i > 0 && p.is_times(i - 1)) && p.word(i + 1) != "for"
        }
        Token::Word(w) => !matches!(w.as_str(), "off" | "save" | "coupon" | "voucher" | "deposit" | "each" | "per" | "was" | "now" | "get" | "about" | "approx" | "minus"),
        Token::Sign(c) => !"%@=~<>/½¼¾".contains(*c) && p.money(i).is_none(),
    })
}

/// An offer with or without a name in front.
pub fn line(text: &str, decimal_comma: bool) -> Result<Offer, String> {
    let text = text.replace('\t', &format!(" {TAB} "));
    let whole = match offer(&text, decimal_comma) {
        Ok(found) => return Ok(found),
        Err(e) => e,
    };
    let mut error = None;
    for (i, c) in text.char_indices().filter(|(_, c)| matches!(c, ':' | ',' | '|' | '-' | '–' | '—' | &TAB)) {
        let (left, right) = (&text[..i], &text[i + c.len_utf8()..]);
        if "-–—".contains(c) && !(left.ends_with(char::is_whitespace) && right.starts_with(char::is_whitespace)) {
            continue;
        }
        let name = left.trim();
        // A number in front of a comma is rather a part of the offer.
        if !is_name(name, matches!(c, ',' | '-' | '–' | '—')) {
            continue;
        }
        let name = name.split(TAB).map(str::trim).collect::<Vec<_>>().join(" ");
        let found = offer(right, decimal_comma).and_then(|o| match name.chars().count() {
            0..=MAX_NAME => Ok(Offer { name: Some(name), ..o }),
            _ => Err(format!("The name is longer than {MAX_NAME} characters.")),
        });
        match found {
            Ok(offer) => return Ok(offer),
            Err(e) if right.contains(|c: char| c.is_ascii_digit()) => error = Some(e),
            Err(_) => {}
        }
    }
    Err(error.unwrap_or(whole))
}

/// `Product, size, price`: words for the columns, without a number.
pub fn is_heading(text: &str) -> bool {
    let fields: Vec<String> = text.split(['\t', ',', '|']).map(|f| f.trim().to_lowercase()).collect();
    fields.len() > 1
        && fields.iter().all(|f| {
            matches!(f.as_str(), "product" | "name" | "item" | "offer" | "brand" | "shop" | "store" | "size" | "pack size" | "amount" | "weight" | "volume" | "contents" | "quantity" | "price" | "total price" | "cost")
        })
}
