//! Prime implicants: the merging step of Quine-McCluskey.

/// A product term. Bit `n - 1 - i` stands for variable i, as in the row numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Cube {
    /// Variables that do not occur in the term.
    pub free: u16,
    /// Values of the other variables.
    pub value: u16,
}

impl Cube {
    pub fn covers(self, row: usize) -> bool {
        (row as u16 ^ self.value) & !self.free == 0
    }

    pub fn literals(self, n: usize) -> usize {
        n - self.free.count_ones() as usize
    }

    /// The covered rows, from low to high.
    pub fn rows(self) -> Vec<usize> {
        let (value, free) = (usize::from(self.value), usize::from(self.free));
        let mut rows = Vec::new();
        let mut part = 0;
        loop {
            rows.push(value | part);
            part = part.wrapping_sub(free) & free;
            if part == 0 {
                return rows;
            }
        }
    }

    /// 1, 0 and - for each variable, such as -100 for BC'D'.
    pub fn pattern(self, n: usize) -> String {
        (0..n)
            .rev()
            .map(|b| match (self.free >> b & 1, self.value >> b & 1) {
                (1, _) => '-',
                (_, 1) => '1',
                _ => '0',
            })
            .collect()
    }

    /// Sorts A before A' before terms without A.
    pub fn key(self, n: usize) -> Vec<u8> {
        self.pattern(n).bytes().map(|c| b"10-".iter().position(|&x| x == c).unwrap_or(0) as u8).collect()
    }
}

/// Every prime implicant of the function that is 1 on `on` rows (don't-cares included).
///
/// All 3^n terms are numbered in base 3, where digit 2 is "-". A term with a
/// "-" is an implicant if both terms it was merged from are, and prime if it
/// cannot be merged further.
pub fn prime_implicants(n: usize, on: &[bool]) -> Vec<Cube> {
    let powers: Vec<usize> = (0..n as u32).map(|i| 3usize.pow(i)).collect();
    let count = 3usize.pow(n as u32);
    let mut implicant = vec![false; count];
    let mut out = Vec::new();
    let digit = |term: usize, b: usize| term / powers[b] % 3;
    for term in 0..count {
        implicant[term] = match (0..n).find(|&b| digit(term, b) == 2) {
            Some(b) => implicant[term - powers[b]] && implicant[term - 2 * powers[b]],
            None => on[(0..n).map(|b| digit(term, b) << b).sum::<usize>()],
        };
    }
    for term in (0..count).filter(|&t| implicant[t]) {
        let can_grow = (0..n).any(|b| {
            let d = digit(term, b);
            d < 2 && implicant[term + (2 - d) * powers[b]]
        });
        if !can_grow {
            let bits = |d: usize| (0..n).filter(|&b| digit(term, b) == d).map(|b| 1u16 << b).sum();
            out.push(Cube { free: bits(2), value: bits(1) });
        }
    }
    out.sort_by_key(|c| c.key(n));
    out
}
