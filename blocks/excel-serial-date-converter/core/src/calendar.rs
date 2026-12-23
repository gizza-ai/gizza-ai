//! Gregorian calendar arithmetic. Days are counted from 1899-12-30.

/// 1899-12-30 counted from 0000-03-01.
const EPOCH: i64 = 693_899;

/// The date must be valid.
pub fn day_number(y: i64, m: i64, d: i64) -> i64 {
    // Years start in March, so that the leap day is the last day of a year.
    let (y, m) = if m > 2 { (y, m - 3) } else { (y - 1, m + 9) };
    y * 365 + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + (m * 153 + 2) / 5 + d - 1 - EPOCH
}

pub fn civil(day: i64) -> (i64, i64, i64) {
    let day = day + EPOCH;
    let era = day.div_euclid(146_097);
    let doe = day.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let m = (5 * doy + 2) / 153;
    let d = doy - (153 * m + 2) / 5 + 1;
    let (m, carry) = if m < 10 { (m + 3, 0) } else { (m - 9, 1) };
    (era * 400 + yoe + carry, m, d)
}

pub fn iso(day: i64) -> String {
    super::iso_date(civil(day))
}

pub fn weekday(day: i64) -> &'static str {
    // 1899-12-30 was a Saturday.
    super::parse::WEEKDAYS[(day + 6).rem_euclid(7) as usize]
}

pub fn days_in_month(y: i64, m: i64) -> i64 {
    match m {
        4 | 6 | 9 | 11 => 30,
        2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29,
        2 => 28,
        _ => 31,
    }
}
