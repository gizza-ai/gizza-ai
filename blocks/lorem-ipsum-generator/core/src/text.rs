//! Builds sentences, and fits a text to an exact number of words or characters.

/// The words of the standard passage and of Cicero, De finibus 1.10.32 and 1.10.33 (45 BC),
/// where the passage comes from. Without "cum", which reads badly in English.
const WORDS: &str = "a ab ad at do ea et eu ex id in ut aut eos est eum hic nam non qui quo rem sed sit vel amet anim \
    aute duis eius elit enim esse fuga illo ipsa iste iure modi nemo nisi odio odit quae quam quas \
    quia quis quod quos sint sunt unde vero alias animi atque autem culpa dicta dolor eaque earum \
    error fugit harum illum ipsam ipsum irure iusto lorem magna magni minim minus natus neque nihil \
    nobis nulla omnis optio porro quasi rerum saepe sequi totam ullam velit vitae aliqua beatae \
    cillum cumque dolore facere fugiat itaque labore libero magnam maxime minima mollit quidem \
    soluta tempor veniam aliquam aliquid aliquip aperiam commodi commodo debitis dolorem dolores \
    dolorum ducimus eiusmod eveniet facilis impedit laboris laborum maiores nostrud nostrum numquam \
    officia placeat quaerat ratione tempora tempore tenetur ullamco adipisci corporis corrupti \
    delectus deleniti deserunt eligendi expedita incidunt mollitia nesciunt occaecat officiis \
    pariatur possimus proident quisquam repellat sapiente suscipit voluptas accusamus assumenda \
    consequat cupidatat doloribus excepteur excepturi explicabo inventore molestiae molestias \
    occaecati provident quibusdam similique veritatis voluptate adipiscing architecto asperiores \
    aspernatur blanditiis cupiditate distinctio doloremque incididunt laboriosam laudantium \
    recusandae reiciendis temporibus voluptatem voluptates voluptatum accusantium consectetur \
    consequatur dignissimos perferendis praesentium repellendus repudiandae consequuntur \
    exercitation perspiciatis voluptatibus reprehenderit exercitationem necessitatibus";

/// The longest word used to fill up an exact number of characters. There are words of every
/// length up to this one.
const LONGEST_FILL: usize = 12;

/// SplitMix64 (Steele, Lea and Flood, 2014).
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number below `n`. Not usize arithmetic: the page runs on a 32-bit platform.
    fn below(&mut self, n: usize) -> usize {
        (((self.next() >> 32) * n as u64) >> 32) as usize
    }
}

/// Words with the punctuation that follows them. Every sentence ends with a full stop.
#[derive(Debug, Clone, PartialEq)]
pub struct Sentence {
    pub words: Vec<String>,
    /// From the classic text, not generated.
    fixed: bool,
}

impl Sentence {
    fn parse(text: &str) -> Self {
        Sentence { words: text.split_whitespace().map(String::from).collect(), fixed: true }
    }

    /// Characters, with single spaces between the words.
    fn len(&self) -> usize {
        self.words.iter().map(|w| w.len() + 1).sum::<usize>().saturating_sub(1)
    }
}

pub fn join(sentences: &[Sentence]) -> String {
    sentences.iter().map(|s| s.words.join(" ")).collect::<Vec<_>>().join(" ")
}

fn capitalised(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map(|c| c.to_ascii_uppercase()).into_iter().chain(chars).collect()
}

fn bare(word: &str) -> String {
    word.trim_end_matches(['.', ',']).to_ascii_lowercase()
}

/// Gives the fixed start sentence by sentence, then generated ones without end.
pub struct Writer {
    rng: Rng,
    words: Vec<&'static str>,
    fixed: std::collections::VecDeque<Sentence>,
    recent: [&'static str; 12],
}

impl Writer {
    pub fn new(rng: Rng, start: &str) -> Self {
        let fixed = start.split_inclusive('.').map(Sentence::parse).filter(|s| !s.words.is_empty()).collect();
        Writer { rng, words: WORDS.split_whitespace().collect(), fixed, recent: [""; 12] }
    }

    /// A word of at least `shortest` letters that is not one of the last few.
    fn word(&mut self, shortest: usize) -> &'static str {
        loop {
            let word = self.words[self.rng.below(self.words.len())];
            if word.len() >= shortest && !self.recent.contains(&word) {
                self.recent.rotate_left(1);
                self.recent[11] = word;
                return word;
            }
        }
    }

    pub fn sentence(&mut self) -> Sentence {
        if let Some(s) = self.fixed.pop_front() {
            return s;
        }
        let n = 6 + self.rng.below(9);
        // In longer sentences, a comma after the third word at the earliest and with at least
        // three words after it.
        let comma = if n >= 8 && self.rng.below(3) > 0 { Some(2 + self.rng.below(n - 5)) } else { None };
        let words = (0..n)
            .map(|i| {
                // No sentence or clause ends in a word such as "et".
                let ends = i + 1 == n || Some(i) == comma;
                let word = self.word(if ends { 4 } else { 2 });
                let word = if i == 0 { capitalised(word) } else { word.into() };
                word + if i + 1 == n { "." } else if Some(i) == comma { "," } else { "" }
            })
            .collect();
        Sentence { words, fixed: false }
    }

    /// Four to seven sentences, or all of the fixed start and nothing else.
    pub fn paragraph(&mut self, only_fixed: bool) -> Vec<Sentence> {
        let n = if only_fixed { self.fixed.len() } else { 4 + self.rng.below(4) };
        (0..n).map(|_| self.sentence()).collect()
    }

    /// Words that take exactly `space` characters, counting one more for each word (the space
    /// before it or the full stop at the end). `space` is at least 2.
    fn fill(&mut self, mut space: usize, previous: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        while space > 0 {
            // A word that is not the last leaves room for one of at least three letters.
            let length = if space - 1 <= LONGEST_FILL { space - 1 } else { 3 + self.rng.below(7) };
            let mut pool: Vec<&str> = self.words.iter().copied().filter(|w| w.len() == length).collect();
            if pool.len() > 1 {
                pool.retain(|w| *w != out.last().map_or(previous, String::as_str));
            }
            let word = pool[self.rng.below(pool.len())];
            out.push(word.into());
            space -= length + 1;
        }
        out
    }
}

/// `n` words. The last sentence is shortened if needed; the flag says so.
pub fn exact_words(writer: &mut Writer, n: usize) -> (Vec<Sentence>, bool) {
    let mut out: Vec<Sentence> = Vec::new();
    let mut left = n;
    while left > 0 {
        let mut s = writer.sentence();
        if s.words.len() <= left {
            left -= s.words.len();
            out.push(s);
            continue;
        }
        s.words.truncate(left);
        finish(&mut s);
        // Rather than a sentence of one or two words, make the one before it longer.
        match out.last_mut() {
            Some(before) if left < 3 && !before.fixed => {
                let end = before.words.len() - 1;
                before.words[end] = bare(&before.words[end]);
                s.words[0] = s.words[0].to_ascii_lowercase();
                before.words.append(&mut s.words);
            }
            _ => out.push(s),
        }
        return (out, true);
    }
    (out, false)
}

fn finish(s: &mut Sentence) {
    if let Some(last) = s.words.last_mut() {
        *last = last.trim_end_matches(['.', ',']).to_string() + ".";
    }
}

/// Exactly `n` characters (at least 2) that end with a whole word and a full stop. The flag
/// says that the ending was changed for it.
pub fn exact_characters(writer: &mut Writer, n: usize) -> (Vec<Sentence>, bool) {
    let mut text: Vec<Sentence> = Vec::new();
    let mut length = 0;
    // Up to the first sentence that goes past the end.
    while length < n {
        let s = writer.sentence();
        length += s.len() + usize::from(!text.is_empty());
        text.push(s);
    }
    if length == n {
        return (text, false);
    }

    // Take words off the end until the space can be filled with a full stop or with words.
    // First in a way that reads well, then in any way: that is for the shortest texts.
    for strict in [true, false] {
        let (mut cut, mut used) = (text.clone(), length);
        while let Some(s) = cut.last_mut() {
            let Some(removed) = s.words.pop() else {
                cut.pop();
                continue;
            };
            // The word and the space before it.
            used = used.saturating_sub(removed.len() + 1);
            if used == 0 {
                break;
            }
            if s.words.is_empty() {
                cut.pop();
            }
            if used <= n && close(writer, &mut cut, n - used, strict) {
                return (cut, true);
            }
        }
    }
    let mut words = writer.fill(n, "");
    words[0] = capitalised(&words[0]);
    let mut s = Sentence { words, fixed: false };
    finish(&mut s);
    (vec![s], true)
}

/// Ends the text after exactly `space` more characters, if that is possible.
fn close(writer: &mut Writer, text: &mut Vec<Sentence>, space: usize, strict: bool) -> bool {
    let Some(s) = text.last_mut() else { return false };
    let Some(last) = s.words.last().cloned() else { return false };
    let least = if strict { 4 } else { 2 };
    let long_enough = |words: usize| !strict || s.fixed || words >= 3;

    if last.ends_with('.') {
        // A new sentence: a space, the words and a full stop.
        let least = if strict && !s.fixed { 14 } else { least };
        if space == 0 {
            return true;
        }
        if space < least + 1 {
            return false;
        }
        let mut words = writer.fill(space - 1, &bare(&last));
        words[0] = capitalised(&words[0]);
        let mut new = Sentence { words, fixed: false };
        finish(&mut new);
        text.push(new);
        return true;
    }
    // A full stop here, in place of a comma if there is one.
    if space == usize::from(!last.ends_with(',')) {
        if !long_enough(s.words.len()) {
            return false;
        }
        finish(s);
        return true;
    }
    if space < least + 1 || !long_enough(s.words.len() + 1) {
        return false;
    }
    let mut words = writer.fill(space - 1, &bare(&last));
    s.words.append(&mut words);
    finish(s);
    true
}
