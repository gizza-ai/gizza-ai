//! The result as text.

use crate::score::Frame;
use crate::{Game, Sheet};

/// `10 + 7 + 3 = 20`, with `?` for rolls that are missing.
pub fn working(frame: &Frame, rolls: &[u8], missing: usize) -> String {
    // A spare is 10, however it was made.
    let mut parts: Vec<String> = match rolls {
        [a, b, rest @ ..] if frame.is_mark() && *a < 10 => {
            std::iter::once(a + b).chain(rest.iter().copied()).map(|p| p.to_string()).collect()
        }
        _ => rolls.iter().map(u8::to_string).collect(),
    };
    parts.extend(std::iter::repeat("?".to_string()).take(missing));
    let sum = parts.join(" + ");
    if missing > 0 {
        return sum;
    }
    format!("{sum} = {}", rolls.iter().map(|p| u32::from(*p)).sum::<u32>())
}

fn plural(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

impl Game {
    /// `Anna` or `Line 2`.
    pub fn label(&self) -> String {
        self.name.clone().unwrap_or_else(|| format!("Line {}", self.line))
    }

    pub fn summary(&self) -> String {
        match &self.open {
            None => format!("Final score {}", self.score),
            Some(open) => format!("Not finished: {} so far, highest possible {}", self.score, open.highest),
        }
    }

    /// Strikes and spares that wait for more rolls: frame and number of rolls.
    pub fn waiting(&self) -> Vec<(usize, usize)> {
        self.frames.iter().filter(|f| f.is_mark && f.rolls_needed > 0).map(|f| (f.frame, f.rolls_needed)).collect()
    }

    fn details(&self) -> String {
        let mut out = String::from("Frame  Rolls  Points             Total\n");
        for f in &self.frames {
            let total = f.total.map_or_else(|| "?".to_string(), |t| t.to_string());
            out.push_str(&format!("{:>5}  {:<5}  {:<17}  {total:>5}\n", f.frame, f.rolls, f.working));
        }
        let Some(open) = &self.open else { return out };
        let done = self.frames.iter().filter(|f| f.total.is_some()).count();
        let waiting = self.waiting().iter().map(|(frame, n)| format!("frame {frame} ({})", plural(*n, "more roll"))).collect::<Vec<_>>();
        out.push_str(&format!(
            "\nScore so far       {} ({})\nWaiting for bonus  {}\nHighest possible   {}, if every roll from here takes all the pins\nLowest possible    {}, if every roll from here takes none\nNext roll          frame {}, roll {}, {} standing\n",
            self.score,
            plural(done, "complete frame"),
            if waiting.is_empty() { "no frame".to_string() } else { waiting.join(", ") },
            open.highest,
            open.lowest,
            open.next_frame,
            open.next_roll,
            plural(open.standing.into(), "pin"),
        ));
        out
    }
}

impl Sheet {
    pub fn summary(&self) -> String {
        match &self.games[..] {
            [game] => match &game.name {
                Some(name) => format!("{name}: {}", game.summary()),
                None => game.summary(),
            },
            games => games.iter().map(|g| format!("{}: {}", g.label(), g.summary())).collect::<Vec<_>>().join("\n"),
        }
    }

    pub fn report(&self) -> String {
        let mut out = self.summary();
        out.push('\n');
        for game in &self.games {
            out.push('\n');
            if self.games.len() > 1 {
                out.push_str(&format!("{}: {}\n", game.label(), game.rolls));
            }
            out.push_str(&game.details());
        }
        if !self.notes.is_empty() {
            out.push_str("\nNotes\n");
            for note in &self.notes {
                out.push_str(&format!("- {note}\n"));
            }
        }
        out.trim_end().to_string()
    }
}
