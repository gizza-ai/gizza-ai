//! Reads data codewords back to tell which encodation scheme each one belongs to
//! (ISO/IEC 16022, 5.2) and where the padding starts.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scheme {
    Ascii,
    C40,
    Text,
    X12,
    Edifact,
    Base256,
}

impl Scheme {
    pub fn name(self) -> &'static str {
        match self {
            Self::Ascii => "ASCII",
            Self::C40 => "C40",
            Self::Text => "Text",
            Self::X12 => "X12",
            Self::Edifact => "EDIFACT",
            Self::Base256 => "Base 256",
        }
    }
}

/// Runs of (scheme, codewords) in order, and the number of codewords before the padding.
/// Latch codewords count for the scheme they switch to.
pub fn trace(cw: &[u8]) -> (Vec<(Scheme, usize)>, usize) {
    let n = cw.len();
    let mut runs: Vec<(Scheme, usize)> = Vec::new();
    let mut add = |scheme, len: usize| {
        match runs.last_mut() {
            _ if len == 0 => {}
            Some((s, l)) if *s == scheme => *l += len,
            _ => runs.push((scheme, len)),
        }
    };
    let mut i = 0;
    while i < n {
        let start = i;
        i += 1;
        let scheme = match cw[start] {
            129 => {
                i = start;
                break;
            }
            code @ (230 | 238 | 239) => {
                // Two codewords hold three values; 254 returns to ASCII. A single last
                // codeword is ASCII without a switch.
                while n - i >= 2 && cw[i] != 254 {
                    i += 2;
                }
                if i < n && cw[i] == 254 {
                    i += 1;
                }
                match code {
                    230 => Scheme::C40,
                    238 => Scheme::X12,
                    _ => Scheme::Text,
                }
            }
            240 => {
                // Three codewords hold four values of six bits; the value 31 returns to ASCII.
                while n - i >= 3 {
                    let bits = u32::from(cw[i]) << 16 | u32::from(cw[i + 1]) << 8 | u32::from(cw[i + 2]);
                    let end = (0..4u32).find(|k| bits >> (18 - 6 * k) & 63 == 31);
                    i += end.map_or(3, |k| (k as usize + 1).min(3));
                    if end.is_some() {
                        break;
                    }
                }
                Scheme::Edifact
            }
            231 => {
                // The length is hidden with the 255-state pattern of Annex B.2.
                let plain = |at: usize| (i32::from(cw[at]) - (149 * (at as i32 + 1) % 255 + 1)).rem_euclid(256) as usize;
                if i < n {
                    let d = plain(i);
                    i += match d {
                        0 => n - i,
                        1..=249 => 1 + d,
                        _ if i + 1 < n => 2 + (d - 249) * 250 + plain(i + 1),
                        _ => 1,
                    };
                }
                Scheme::Base256
            }
            241 => {
                i += match cw.get(i) {
                    Some(0..=127) => 1,
                    Some(128..=191) => 2,
                    _ => 3,
                };
                Scheme::Ascii
            }
            _ => Scheme::Ascii,
        };
        i = i.min(n);
        add(scheme, i - start);
    }
    (runs, i)
}
