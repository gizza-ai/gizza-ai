//! gizza-ai/sort-lines core — sort the lines of a block of text.
//! Pure-Rust, no deps beyond serde. Shared by the chat skill block and the page.
//!
//! Supports alphabetical or numeric ordering, ascending or descending, optional
//! case-insensitive comparison, optional whitespace trimming for the comparison
//! key, optional removal of duplicate lines, and an option to drop blank lines.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    Asc,
    Desc,
}

impl Order {
    pub fn parse(s: &str) -> Result<Order, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "asc" | "ascending" | "" => Ok(Order::Asc),
            "desc" | "descending" => Ok(Order::Desc),
            other => Err(format!("unknown order '{other}' (use asc or desc)")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// Lexicographic, by Unicode scalar value.
    Alpha,
    /// Parse a leading number from each line; non-numeric lines sort last.
    Numeric,
    /// Natural order: digit runs compared as numbers (e.g. file2 < file10).
    Natural,
    /// Sort by line length (shortest first under asc).
    Length,
}

impl Method {
    pub fn parse(s: &str) -> Result<Method, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "alpha" | "alphabetical" | "" => Ok(Method::Alpha),
            "numeric" | "number" => Ok(Method::Numeric),
            "natural" => Ok(Method::Natural),
            "length" => Ok(Method::Length),
            other => Err(format!(
                "unknown method '{other}' (use alpha, numeric, natural or length)"
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Output {
    /// Number of input lines.
    pub total: usize,
    /// Number of output lines (after optional dedup / blank removal).
    pub lines: usize,
    /// Number of duplicate lines removed (0 if dedup off).
    pub removed_duplicates: usize,
    /// The sorted text.
    pub result: String,
}

/// Parse a leading (possibly signed/decimal) number from the start of `s`,
/// skipping leading whitespace. Returns None when no number is present.
/// `thousands` reads `1,000` as 1000 instead of stopping at the comma.
fn leading_number(s: &str, thousands: bool) -> Option<f64> {
    let t = s.trim_start();
    let bytes = t.as_bytes();
    let mut end = 0;
    let mut seen_digit = false;
    let mut seen_dot = false;
    while end < bytes.len() {
        let c = bytes[end] as char;
        if end == 0 && (c == '-' || c == '+') {
            end += 1;
            continue;
        }
        if c.is_ascii_digit() {
            seen_digit = true;
            end += 1;
        } else if c == '.' && !seen_dot {
            seen_dot = true;
            end += 1;
        } else {
            break;
        }
    }
    if !seen_digit {
        return None;
    }
    let mut number = t[..end].to_string();
    // Thousands groups: `1,000` and `-12,345.6`, but not the list `1,2`.
    let int_digits = number.trim_start_matches(['-', '+']).len();
    if thousands && !seen_dot && (1..=3).contains(&int_digits) {
        while bytes.get(end) == Some(&b',')
            && bytes.len() >= end + 4
            && bytes[end + 1..end + 4].iter().all(u8::is_ascii_digit)
            && !bytes.get(end + 4).is_some_and(u8::is_ascii_digit)
        {
            number.push_str(&t[end + 1..end + 4]);
            end += 4;
        }
        if number.len() > int_digits + 1 && bytes.get(end) == Some(&b'.') {
            let frac = bytes[end + 1..].iter().take_while(|b| b.is_ascii_digit()).count();
            number.push_str(&t[end..end + 1 + frac]);
            end += 1 + frac;
        }
    }
    // Exponent: `1e3`, `2.5E-4`.
    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(bytes.get(end + 1), Some(b'-' | b'+')));
        let digits = bytes[(end + 1 + sign).min(bytes.len())..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count();
        if digits > 0 {
            number.push_str(&t[end..end + 1 + sign + digits]);
        }
    }
    number.parse::<f64>().ok()
}

/// Whether the leading number of `s` has commas that are not thousands
/// separators, as in the rows `2,50` or `1000,200`. One such line means commas
/// separate fields throughout, so `1,200` is not twelve hundred there either.
fn has_field_comma(s: &str) -> bool {
    let t = s.trim_start().trim_start_matches(['-', '+']);
    let run = t.find(|c: char| !c.is_ascii_digit() && c != ',').unwrap_or(t.len());
    let mut groups = t[..run].trim_end_matches(',').split(',');
    let first = groups.next().unwrap_or("");
    let mut rest = groups.peekable();
    rest.peek().is_some() && (!(1..=3).contains(&first.len()) || rest.any(|g| g.len() != 3))
}

/// Compare two digit-runs / non-digit-runs for a natural ordering.
fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let mut ai = a.chars().peekable();
    let mut bi = b.chars().peekable();
    loop {
        match (ai.peek().copied(), bi.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(ca), Some(cb)) => {
                if ca.is_ascii_digit() && cb.is_ascii_digit() {
                    // Compare the full digit runs as numbers.
                    let mut na = String::new();
                    while let Some(&c) = ai.peek() {
                        if c.is_ascii_digit() {
                            na.push(c);
                            ai.next();
                        } else {
                            break;
                        }
                    }
                    let mut nb = String::new();
                    while let Some(&c) = bi.peek() {
                        if c.is_ascii_digit() {
                            nb.push(c);
                            bi.next();
                        } else {
                            break;
                        }
                    }
                    // Strip leading zeros for the numeric comparison, then fall
                    // back to length, then to the original strings for ties.
                    let ta = na.trim_start_matches('0');
                    let tb = nb.trim_start_matches('0');
                    let ord = ta.len().cmp(&tb.len()).then_with(|| ta.cmp(tb));
                    if ord != Ordering::Equal {
                        return ord;
                    }
                    // Shorter zero-prefix sorts first for stable, predictable output.
                    let ord = na.len().cmp(&nb.len());
                    if ord != Ordering::Equal {
                        return ord;
                    }
                } else {
                    let ord = ca.cmp(&cb);
                    if ord != Ordering::Equal {
                        return ord;
                    }
                    ai.next();
                    bi.next();
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn sort(
    text: &str,
    method: Method,
    order: Order,
    ignore_case: bool,
    trim: bool,
    unique: bool,
    remove_blank: bool,
) -> Result<Output, String> {
    use std::cmp::Ordering;

    let mut lines: Vec<&str> = text.lines().collect();
    let total = lines.len();

    if remove_blank {
        lines.retain(|l| !l.trim().is_empty());
    }

    // Comparison key: optionally trimmed and/or lowercased.
    let key = |l: &str| -> String {
        let s = if trim { l.trim() } else { l };
        if ignore_case {
            s.to_lowercase()
        } else {
            s.to_string()
        }
    };

    let thousands = !lines.iter().any(|l| has_field_comma(l));

    lines.sort_by(|a, b| {
        let ord = match method {
            Method::Alpha => key(a).cmp(&key(b)),
            Method::Length => {
                let la = if trim { a.trim() } else { a };
                let lb = if trim { b.trim() } else { b };
                la.chars()
                    .count()
                    .cmp(&lb.chars().count())
                    .then_with(|| key(a).cmp(&key(b)))
            }
            Method::Natural => natural_cmp(&key(a), &key(b)),
            Method::Numeric => {
                let na = leading_number(a, thousands);
                let nb = leading_number(b, thousands);
                match (na, nb) {
                    (Some(x), Some(y)) => {
                        x.partial_cmp(&y).unwrap_or(Ordering::Equal).then_with(|| key(a).cmp(&key(b)))
                    }
                    // Numeric lines sort before non-numeric lines (ascending).
                    (Some(_), None) => Ordering::Less,
                    (None, Some(_)) => Ordering::Greater,
                    (None, None) => key(a).cmp(&key(b)),
                }
            }
        };
        ord
    });

    if order == Order::Desc {
        lines.reverse();
    }

    let mut removed_duplicates = 0;
    if unique {
        let mut seen = std::collections::HashSet::new();
        let mut out: Vec<&str> = Vec::with_capacity(lines.len());
        for l in lines {
            if seen.insert(key(l)) {
                out.push(l);
            } else {
                removed_duplicates += 1;
            }
        }
        lines = out;
    }

    Ok(Output {
        total,
        lines: lines.len(),
        removed_duplicates,
        result: lines.join("\n"),
    })
}

/// Human-readable rendering used by the page — just the sorted text.
#[allow(clippy::too_many_arguments)]
pub fn render(
    text: &str,
    method: Method,
    order: Order,
    ignore_case: bool,
    trim: bool,
    unique: bool,
    remove_blank: bool,
) -> Result<String, String> {
    Ok(sort(text, method, order, ignore_case, trim, unique, remove_blank)?.result)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRUITS: &str = "banana\nApple\ncherry\napple\nDate";

    fn s(
        text: &str,
        method: Method,
        order: Order,
        ic: bool,
        trim: bool,
        uniq: bool,
        rb: bool,
    ) -> String {
        sort(text, method, order, ic, trim, uniq, rb).unwrap().result
    }

    #[test]
    fn alpha_asc_case_sensitive() {
        // Uppercase letters sort before lowercase in Unicode order.
        let o = s(FRUITS, Method::Alpha, Order::Asc, false, false, false, false);
        assert_eq!(o, "Apple\nDate\napple\nbanana\ncherry");
    }

    #[test]
    fn alpha_desc() {
        let o = s(FRUITS, Method::Alpha, Order::Desc, false, false, false, false);
        assert_eq!(o, "cherry\nbanana\napple\nDate\nApple");
    }

    #[test]
    fn alpha_ignore_case() {
        let o = s(FRUITS, Method::Alpha, Order::Asc, true, false, false, false);
        // apple/Apple tie (stable -> input order: Apple then apple), banana, cherry, Date
        assert_eq!(o, "Apple\napple\nbanana\ncherry\nDate");
    }

    #[test]
    fn numeric_sort() {
        let t = "10 apples\n2 pears\n1 plum\n30 figs";
        let o = s(t, Method::Numeric, Order::Asc, false, false, false, false);
        assert_eq!(o, "1 plum\n2 pears\n10 apples\n30 figs");
    }

    #[test]
    fn numeric_non_numeric_last() {
        let t = "5\nhello\n2\nworld";
        let o = s(t, Method::Numeric, Order::Asc, false, false, false, false);
        assert_eq!(o, "2\n5\nhello\nworld");
    }

    #[test]
    fn natural_sort() {
        let t = "file10\nfile2\nfile1\nfile20";
        let o = s(t, Method::Natural, Order::Asc, false, false, false, false);
        assert_eq!(o, "file1\nfile2\nfile10\nfile20");
    }

    #[test]
    fn length_sort() {
        let t = "ccc\na\nbb\ndddd";
        let o = s(t, Method::Length, Order::Asc, false, false, false, false);
        assert_eq!(o, "a\nbb\nccc\ndddd");
    }

    #[test]
    fn unique_removes_dups() {
        let t = "b\na\nb\na\nc";
        let out = sort(t, Method::Alpha, Order::Asc, false, false, true, false).unwrap();
        assert_eq!(out.result, "a\nb\nc");
        assert_eq!(out.removed_duplicates, 2);
        assert_eq!(out.lines, 3);
        assert_eq!(out.total, 5);
    }

    #[test]
    fn trim_key_and_remove_blank() {
        let t = "  b\n\na \n   \n  a";
        let out = sort(t, Method::Alpha, Order::Asc, false, true, true, true).unwrap();
        // blanks removed; "a " and "  a" both trim to "a" -> dedup to 1
        assert_eq!(out.result, "a \n  b");
        assert_eq!(out.removed_duplicates, 1);
    }

    #[test]
    fn parse_helpers() {
        assert_eq!(Order::parse("DESC").unwrap(), Order::Desc);
        assert!(Order::parse("sideways").is_err());
        assert_eq!(Method::parse("natural").unwrap(), Method::Natural);
        assert!(Method::parse("bogus").is_err());
    }

    #[test]
    fn leading_number_parsing() {
        assert_eq!(leading_number("  -3.5 foo", true), Some(-3.5));
        assert_eq!(leading_number("42", true), Some(42.0));
        assert_eq!(leading_number("foo", true), None);
        assert_eq!(leading_number("", true), None);
    }

    #[test]
    fn leading_number_reads_thousands_and_exponents() {
        for (s, want) in [
            ("1,000", 1000.0), ("-12,345.6 kg", -12345.6), ("1e3", 1000.0), ("2.5E-1", 0.25),
            ("1,2", 1.0), ("1,0000", 1.0), ("10 eggs", 10.0), ("3e", 3.0), ("5é", 5.0),
        ] {
            assert_eq!(leading_number(s, true), Some(want), "{s}");
        }
        assert_eq!(leading_number("1,200", false), Some(1.0));
    }

    #[test]
    fn commas_are_fields_when_any_line_says_so() {
        let sorted = |t: &str| {
            sort(t, Method::Numeric, Order::Asc, false, false, false, false).unwrap().result
        };
        assert_eq!(sorted("10,5\n3,100\n1,200\n2,50"), "1,200\n2,50\n3,100\n10,5");
        assert_eq!(sorted("1,200\n950\n-1,000.5\n12,000,000"), "-1,000.5\n950\n1,200\n12,000,000");
        assert_eq!(sorted("1000,200\n2,300"), "2,300\n1000,200");
    }
}
