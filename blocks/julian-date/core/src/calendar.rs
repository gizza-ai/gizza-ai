//! Day arithmetic in the Julian and Gregorian calendars. A day is counted by its
//! Julian Day Number, the JD at its noon: 2000-01-01 is 2451545.

/// Year (astronomical: 0 is 1 BC), month, day.
pub type Date = (i64, i64, i64);

/// 1582-10-15, the first day of the Gregorian calendar.
pub const FIRST_GREGORIAN_DAY: i64 = 2_299_161;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Calendar {
    Julian,
    Gregorian,
}

impl Calendar {
    pub fn name(self) -> &'static str {
        match self {
            Calendar::Julian => "julian",
            Calendar::Gregorian => "gregorian",
        }
    }

    /// The date must be valid.
    pub fn day(self, (y, m, d): Date) -> i64 {
        // Years start in March, so that the leap day is the last day of a year.
        let (y, m) = if m > 2 { (y, m - 3) } else { (y - 1, m + 9) };
        let days = y * 365 + y.div_euclid(4) + (m * 153 + 2) / 5 + d - 1;
        match self {
            // 0000-03-01 is day 1721118 in the Julian calendar and 1721120 in the Gregorian.
            Calendar::Julian => days + 1_721_118,
            Calendar::Gregorian => days - y.div_euclid(100) + y.div_euclid(400) + 1_721_120,
        }
    }

    pub fn date(self, day: i64) -> Date {
        // Whole cycles of 4 or 400 years, and the year and day within one.
        let (cycle_years, cycle, year, rest) = match self {
            Calendar::Julian => {
                let days = day - 1_721_118;
                let rest = days.rem_euclid(1461);
                let year = (rest - rest / 1460) / 365;
                (4, days.div_euclid(1461), year, rest - 365 * year)
            }
            Calendar::Gregorian => {
                let days = day - 1_721_120;
                let rest = days.rem_euclid(146_097);
                let year = (rest - rest / 1460 + rest / 36_524 - rest / 146_096) / 365;
                (400, days.div_euclid(146_097), year, rest - (365 * year + year / 4 - year / 100))
            }
        };
        let m = (5 * rest + 2) / 153;
        let d = rest - (153 * m + 2) / 5 + 1;
        let y = cycle * cycle_years + year;
        if m < 10 {
            (y, m + 3, d)
        } else {
            (y + 1, m - 9, d)
        }
    }

    pub fn days_in_month(self, y: i64, m: i64) -> i64 {
        let leap = y % 4 == 0 && (self == Calendar::Julian || y % 100 != 0 || y % 400 == 0);
        match m {
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => 31,
        }
    }

    pub fn has(self, (y, m, d): Date) -> bool {
        (1..=12).contains(&m) && (1..=self.days_in_month(y, m)).contains(&d)
    }
}

pub const WEEKDAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

/// Day 0 was a Monday.
pub fn weekday(day: i64) -> &'static str {
    WEEKDAYS[day.rem_euclid(7) as usize]
}

pub fn iso((y, m, d): Date) -> String {
    let sign = if y < 0 { "-" } else { "" };
    format!("{sign}{:04}-{m:02}-{d:02}", y.abs())
}
