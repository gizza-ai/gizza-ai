//! The RAID levels: names, smallest number of disks and ways to divide them.
use gizza_ai_number_text::shorten;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    R0,
    R1,
    R5,
    R6,
    R10,
    R50,
    R60,
}

impl Level {
    pub const ALL: [Level; 7] = [Level::R0, Level::R1, Level::R5, Level::R6, Level::R10, Level::R50, Level::R60];
    /// The values of the parameter.
    pub const KEYS: [&'static str; 8] = ["all", "0", "1", "5", "6", "10", "50", "60"];

    pub fn key(self) -> &'static str {
        Self::KEYS[self as usize + 1]
    }

    pub fn name(self) -> String {
        format!("RAID {}", self.key())
    }

    /// None is the comparison of all levels.
    pub fn read(text: &str) -> Result<Option<Level>, String> {
        let lower = text.trim().to_lowercase();
        let rest = lower.strip_prefix("raid").map_or(lower.as_str(), |r| r.trim_start_matches([' ', '-', '_']));
        let key = match rest {
            "" | "all" if rest == lower => return Ok(None),
            "1+0" => "10",
            "5+0" => "50",
            "6+0" => "60",
            other => other,
        };
        if let Some(level) = Self::ALL.into_iter().find(|l| l.key() == key) {
            return Ok(Some(level));
        }
        let shown = shorten(text.trim(), 40);
        Err(match key {
            "01" | "0+1" => format!("level: \"{shown}\" is a mirror of two stripe sets, which is not covered. Its capacity is that of RAID 10, but fewer combinations of failed disks are survived."),
            _ => format!("level: \"{shown}\" is not covered. Use 0, 1, 5, 6, 10, 50, 60, or all to compare them. Synology SHR, ZFS RAID-Z and Unraid follow rules of their own."),
        })
    }

    /// Fewest disks in a group, for the levels with groups.
    pub fn per_group(self) -> Option<u64> {
        match self {
            Level::R50 => Some(3),
            Level::R60 => Some(4),
            _ => None,
        }
    }

    pub fn min_disks(self) -> u64 {
        match self {
            Level::R0 | Level::R1 => 2,
            Level::R5 => 3,
            Level::R6 | Level::R10 => 4,
            Level::R50 => 6,
            Level::R60 => 8,
        }
    }

    /// Every number of equal groups that is possible with this many disks, the smallest first.
    pub fn splits(self, disks: u64) -> impl Iterator<Item = u64> {
        let per_group = self.per_group().unwrap_or(u64::MAX);
        (2..=disks / per_group).filter(move |g| disks % g == 0)
    }
}
