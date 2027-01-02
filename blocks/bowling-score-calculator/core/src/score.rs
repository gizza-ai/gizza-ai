//! The frames, and the traditional scoring of USBC Playing Rules 2a and 3a to 3f: a strike counts
//! 10 plus the next two rolls, a spare 10 plus the next roll.

use crate::read::{short, Line, Mark};

pub const FRAMES: usize = 10;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    /// From 1 to 10.
    pub number: usize,
    /// The pins of each roll.
    pub pins: Vec<u8>,
    /// As on a score sheet: `X`, `7/`, `9-`, `F8`, `X81`.
    pub shown: String,
}

impl Frame {
    fn new(number: usize) -> Self {
        Frame { number, pins: Vec::new(), shown: String::new() }
    }

    fn sum(&self) -> u8 {
        self.pins.iter().sum()
    }

    fn is_last(&self) -> bool {
        self.number == FRAMES
    }

    /// A strike or a spare: the frame counts three rolls.
    pub fn is_mark(&self) -> bool {
        self.pins.first() == Some(&10) || self.pins.iter().take(2).sum::<u8>() == 10
    }

    /// No more rolls in this frame.
    pub fn is_complete(&self) -> bool {
        match self.pins.len() {
            0 => false,
            1 => !self.is_last() && self.pins[0] == 10,
            2 => !self.is_last() || self.sum() < 10,
            _ => true,
        }
    }

    /// Pins standing, and whether they were just set up. In the tenth frame that happens again
    /// after a strike or a spare.
    pub fn standing(&self) -> (u8, bool) {
        self.pins.iter().fold((10, true), |(standing, _), p| match standing - p {
            0 => (10, true),
            left => (left, false),
        })
    }

    fn push(&mut self, pins: u8, foul: bool) {
        let (standing, fresh) = self.standing();
        self.shown.push(match pins {
            0 if foul => 'F',
            0 => '-',
            10 if fresh => 'X',
            p if p == standing && !fresh => '/',
            p => char::from(b'0' + p),
        });
        self.pins.push(pins);
    }
}

fn next_frame(frames: &mut Vec<Frame>) -> Option<&mut Frame> {
    if frames.last().map_or(true, Frame::is_complete) {
        if frames.len() == FRAMES {
            return None;
        }
        frames.push(Frame::new(frames.len() + 1));
    }
    frames.last_mut()
}

/// Every roll alone, and a 0 after each strike before the tenth frame: some lists fill the second
/// box of a strike with a 0.
fn zero_after_strikes(line: &Line) -> bool {
    let tens: Vec<usize> = (0..line.marks.len()).filter(|i| matches!(line.marks[*i], Mark::Strike | Mark::Pins(10)) && i % 2 == 0 && *i < 18).collect();
    let alone = line.groups.iter().all(|g| g.end - g.start == line.marks.len() && g.text.contains([' ', ',', '\t', '|']));
    alone && !tens.is_empty() && tens.iter().all(|i| line.marks.get(i + 1) == Some(&Mark::Pins(0)))
}

/// The frames of a line. Notes go to `line.notes`.
pub fn frames(line: &mut Line) -> Result<Vec<Frame>, String> {
    let zeros = zero_after_strikes(line);
    let mut notes = Vec::new();
    let frames = walk(line, &mut notes).map_err(|e| {
        if zeros {
            format!("{e} If the 0 or - after each strike only fills its second box, leave it out.")
        } else {
            e
        }
    })?;
    if zeros {
        notes.push("The 0 or - after a strike was read as the next roll, one that took no pins. If it only fills the second box of the strike, leave it out.".into());
    }
    line.notes.append(&mut notes);
    Ok(frames)
}

fn walk(line: &Line, notes: &mut Vec<String>) -> Result<Vec<Frame>, String> {
    let mut frames = Vec::new();
    let count = line.marks.len();
    for (i, mark) in line.marks.iter().enumerate() {
        let Some(frame) = next_frame(&mut frames) else {
            let last = frames.last().map_or("", |f: &Frame| f.shown.as_str());
            let extra = count - i;
            return Err(format!("Frame 10: the game is over after {last}, but {extra} more {} after it. The tenth frame has a third roll only after a strike or a spare. Take out what is too much, or put the next game on its own line.", if extra == 1 { "roll comes" } else { "rolls come" }));
        };
        let n = frame.number;
        let at = |e: String| format!("Frame {n}: {e}");
        let before = frame.shown.clone();

        if let Some(g) = line.groups.iter().find(|g| g.start == i && n < FRAMES) {
            if !before.is_empty() {
                return Err(at(format!("there is only one roll, {before}, before \"{}\". Write both rolls of the frame together, such as {before}- if the second roll took no pins, or {before}/ for a spare.", short(&g.text))));
            }
            let b: Vec<char> = g.text.chars().collect();
            if let [a @ '1'..='9', sign @ ('-' | '–' | '—' | '−' | '/'), c @ '0'..='9'] = b[..] {
                let (first, what) = if sign == '/' { (format!("{a}/"), "a spare") } else { (format!("{a}-"), "a miss") };
                return Err(at(format!("\"{}\" is unclear. Write {first} {c} for {what} and then {c} in the next frame, or {a} {c} for two rolls of {a} and {c}.", g.text)));
            }
        }

        let (standing, fresh) = frame.standing();
        let (pins, foul) = match mark {
            Mark::Strike if fresh => (10, false),
            Mark::Strike => {
                let last = before.chars().last().unwrap_or('-');
                let missing = if n < FRAMES { format!(" If the second roll is missing, write it: {last}- when it took no pins.") } else { String::new() };
                return Err(at(format!("X cannot come right after {last}, because X is all ten pins with the first ball. Write {last}/ if this roll took all the pins that were left.{missing}")));
            }
            Mark::Spare if fresh => {
                return Err(at(format!("/ cannot be the first roll{}, because it stands for the pins that are left. Write X for all ten pins with one ball, or -/ for none and then all ten.", if before.is_empty() { String::new() } else { format!(" after {before}, when all ten pins are set up again") })));
            }
            Mark::Spare => (standing, false),
            Mark::Foul => (0, true),
            Mark::Pins(p) if *p > standing => {
                return Err(at(format!("{p} pins after {} is too many: only {standing} {} standing. Check both numbers, or whether a roll is missing before them.", 10 - standing, if standing == 1 { "pin is" } else { "pins are" })));
            }
            Mark::Pins(p) => (*p, false),
        };
        if let (Mark::Pins(p), false) = (mark, fresh) {
            let first = 10 - standing;
            if *p == 10 {
                notes.push(format!("Frame {n}: 0 and then 10 is a spare, not a strike, because it took two balls."));
            } else if *p == standing && !line.pin_counts {
                notes.push(format!("Frame {n}: {first} and {p} are all ten pins, so this is a spare, {first}/."));
            }
        }
        frame.push(pins, foul);

        let open_end = !frame.is_complete() && n < FRAMES && i + 1 < count;
        if let Some(g) = line.groups.iter().find(|g| g.end == i + 1 && open_end) {
            let strike_box = matches!(line.marks[g.start..g.end], [Mark::Strike | Mark::Pins(10), Mark::Pins(0)]);
            return Err(if strike_box {
                format!("Frame {}: \"{}\" has a second roll after a strike. A strike is the only roll of its frame: write only {}.", n - 1, short(&g.text), if line.pin_counts { "10" } else { "X" })
            } else {
                at(format!("\"{}\" ends with the first roll of this frame, {}, and the next group does not belong to it. Write the two rolls of each frame together, such as 72 7/ 9-, and a strike as X.", short(&g.text), frame.shown))
            });
        }
    }
    Ok(frames)
}

/// The rolls that count for a frame, as far as they are there, and how many are missing.
pub fn counted(frames: &[Frame], index: usize) -> (Vec<u8>, usize) {
    let need = if frames[index].is_mark() { 3 } else { 2 };
    let rolls: Vec<u8> = frames[index..].iter().flat_map(|f| f.pins.iter().copied()).take(need).collect();
    let missing = need - rolls.len();
    (rolls, missing)
}

/// Points of each frame; `None` while rolls are missing.
pub fn points(frames: &[Frame]) -> Vec<Option<u32>> {
    (0..frames.len())
        .map(|i| {
            let (rolls, missing) = counted(frames, i);
            (missing == 0).then(|| rolls.iter().map(|p| u32::from(*p)).sum())
        })
        .collect()
}

pub fn is_finished(frames: &[Frame]) -> bool {
    frames.len() == FRAMES && frames.last().is_some_and(Frame::is_complete)
}

/// The final score if every further roll takes all standing pins, or none.
pub fn final_score(frames: &[Frame], all_pins: bool) -> u32 {
    let mut frames = frames.to_vec();
    while let Some(frame) = next_frame(&mut frames) {
        let pins = if all_pins { frame.standing().0 } else { 0 };
        frame.push(pins, false);
    }
    points(&frames).into_iter().flatten().sum()
}
