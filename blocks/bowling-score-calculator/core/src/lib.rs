//! Ten-pin bowling: the score of each frame and of the game, from the rolls. For a game that is not
//! finished also the frames that wait for more rolls and the highest and lowest possible score.

mod read;
mod report;
mod score;

/// Longest input, in characters.
pub const MAX_CHARS: usize = 10_000;
/// Games (lines that are not empty).
pub const MAX_GAMES: usize = 50;
/// Characters in a name.
pub const MAX_NAME: usize = 40;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameScore {
    /// From 1 to 10.
    pub frame: usize,
    /// As on a score sheet, such as `7/`.
    pub rolls: String,
    /// The pins of each roll.
    pub pins: Vec<u8>,
    /// `10 + 7 + 3 = 20`, or `10 + 7 + ?`.
    pub working: String,
    /// `None` while rolls are missing.
    pub points: Option<u32>,
    /// Running total.
    pub total: Option<u32>,
    /// Rolls still missing for the points of this frame.
    pub rolls_needed: usize,
    /// A strike or a spare.
    pub is_mark: bool,
}

/// What can still happen in a game that is not finished.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Open {
    pub highest: u32,
    pub lowest: u32,
    /// Frame, roll in the frame and standing pins of the next roll.
    pub next_frame: usize,
    pub next_roll: usize,
    pub standing: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Game {
    pub line: usize,
    pub name: Option<String>,
    /// The game as it was read, such as `X 7/ 9-`.
    pub rolls: String,
    pub frames: Vec<FrameScore>,
    /// The sum of the frames that have all their rolls: the final score of a finished game.
    pub score: u32,
    /// `None` when the game is finished.
    pub open: Option<Open>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    pub games: Vec<Game>,
    pub notes: Vec<String>,
}

/// One game on each line, such as `X 7/ 9- X -8 8/ -6 X X X81` or `10 7 3 9 0`.
pub fn score(games: &str) -> Result<Sheet, String> {
    if games.chars().nth(MAX_CHARS).is_some() {
        return Err(format!("The text is longer than {MAX_CHARS} characters. Enter fewer games at a time."));
    }
    let lines: Vec<(usize, &str)> = games.lines().enumerate().map(|(i, l)| (i + 1, l)).filter(|(_, l)| !l.trim().is_empty()).collect();
    if lines.is_empty() {
        return Err(format!("There is no game to score. Write the rolls of one game, such as {}.", read::EXAMPLE));
    }
    if lines.len() > MAX_GAMES {
        return Err(format!("There are {} lines with a game, and {MAX_GAMES} is the limit. Enter fewer games at a time.", lines.len()));
    }
    let several = lines.len() > 1;
    let place = |number: usize, name: Option<&str>| match name {
        _ if !several => String::new(),
        Some(name) => format!("Line {number} ({name}): "),
        None => format!("Line {number}: "),
    };

    let mut read = Vec::new();
    for (number, text) in lines {
        read.push((number, read::line(text).map_err(|e| place(number, None) + &e)?));
    }
    if several && read.iter().all(|(_, l)| l.name.is_none() && l.marks.len() <= 3) {
        return Err(format!("Each line has one frame or less, so this can be one game or several games. Write all rolls of a game on one line, such as {}. For several games that have just begun, put a name in front: Anna: X.", read::EXAMPLE));
    }

    let mut sheet = Sheet { games: Vec::new(), notes: Vec::new() };
    for (number, mut line) in read {
        let prefix = place(number, line.name.as_deref());
        let frames = score::frames(&mut line).map_err(|e| prefix.clone() + &e)?;
        sheet.notes.extend(line.notes.into_iter().map(|n| prefix.clone() + &n));
        sheet.games.push(game(number, line.name, &frames));
    }
    if sheet.games.windows(2).any(|g| g[0].open.is_some() && g[0].name.is_none() && g[1].name.is_none()) {
        sheet.notes.push("Each line was scored as its own game. If one game goes on over two lines, put it on one line.".into());
    }
    Ok(sheet)
}

fn game(line: usize, name: Option<String>, frames: &[score::Frame]) -> Game {
    let mut score = 0;
    let scored = score::points(frames).into_iter().enumerate().map(|(i, points)| {
        let (rolls, rolls_needed) = score::counted(frames, i);
        score += points.unwrap_or(0);
        FrameScore {
            frame: frames[i].number,
            rolls: frames[i].shown.clone(),
            pins: frames[i].pins.clone(),
            working: report::working(&frames[i], &rolls, rolls_needed),
            points,
            total: points.map(|_| score),
            rolls_needed,
            is_mark: frames[i].is_mark(),
        }
    });
    let scored: Vec<FrameScore> = scored.collect();
    let open = (!score::is_finished(frames)).then(|| {
        let (next_frame, next_roll, standing) = match frames.last() {
            Some(f) if !f.is_complete() => (f.number, f.pins.len() + 1, f.standing().0),
            _ => (frames.len() + 1, 1, 10),
        };
        Open { highest: score::final_score(frames, true), lowest: score::final_score(frames, false), next_frame, next_roll, standing }
    });
    let rolls = frames.iter().map(|f| f.shown.as_str()).collect::<Vec<_>>().join(" ");
    Game { line, name, rolls, frames: scored, score, open }
}

#[cfg(test)]
mod tests;
