//! A calendar date, for daily puzzles.
//!
//! Spec: `openspec/changes/add-daily-puzzle/specs/daily-puzzle/spec.md` (Open
//! Days).

use std::fmt;
use std::str::FromStr;

/// A real date of the Gregorian calendar, from year 1 to 9999.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day {
    // In this order, so the derived order is the calendar's.
    year: u16,
    month: u8,
    day: u8,
}

impl Day {
    /// `None` if there is no such date.
    pub fn new(year: u16, month: u8, day: u8) -> Option<Self> {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let days = match month {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            1..=12 => 31,
            _ => return None,
        };
        ((1..=9999).contains(&year) && (1..=days).contains(&day)).then_some(Self {
            year,
            month,
            day,
        })
    }

    pub fn year(self) -> u16 {
        self.year
    }

    pub fn month(self) -> u8 {
        self.month
    }

    pub fn day(self) -> u8 {
        self.day
    }

    /// The day after this one. `None` after the last day of year 9999.
    pub fn next(self) -> Option<Self> {
        let Self { year, month, day } = self;
        Self::new(year, month, day + 1)
            .or_else(|| Self::new(year, month + 1, 1))
            .or_else(|| Self::new(year + 1, 1, 1))
    }
}

/// As in `2027-01-13`.
impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Reads exactly what [`Display`](fmt::Display) writes.
impl FromStr for Day {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        let mut parts = s.splitn(3, '-');
        let mut part = || parts.next().unwrap_or_default();
        let (year, month, day) = (part().parse(), part().parse(), part().parse());
        match (year, month, day) {
            (Ok(y), Ok(m), Ok(d)) => Self::new(y, m, d).filter(|day| day.to_string() == s),
            _ => None,
        }
        .ok_or_else(|| format!("not a date: {s:?}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(year: u16, month: u8, day: u8) -> Day {
        Day::new(year, month, day).expect("a real date")
    }

    #[test]
    fn only_real_dates() {
        for (y, m, d) in [(2027, 1, 31), (2028, 2, 29), (2000, 2, 29), (2027, 12, 31)] {
            assert!(Day::new(y, m, d).is_some(), "{y}-{m}-{d}");
        }
        for (y, m, d) in [
            (2027, 2, 29),
            (2100, 2, 29),
            (2027, 4, 31),
            (2027, 1, 0),
            (2027, 0, 1),
            (2027, 13, 1),
            (0, 1, 1),
            (10_000, 1, 1),
        ] {
            assert!(Day::new(y, m, d).is_none(), "{y}-{m}-{d}");
        }
    }

    #[test]
    fn next_day_crosses_months_and_years() {
        assert_eq!(day(2027, 1, 13).next(), Some(day(2027, 1, 14)));
        assert_eq!(day(2027, 1, 31).next(), Some(day(2027, 2, 1)));
        assert_eq!(day(2028, 2, 28).next(), Some(day(2028, 2, 29)));
        assert_eq!(day(2027, 2, 28).next(), Some(day(2027, 3, 1)));
        assert_eq!(day(2027, 12, 31).next(), Some(day(2028, 1, 1)));
        assert_eq!(day(9999, 12, 31).next(), None);
    }

    #[test]
    fn days_are_in_calendar_order() {
        assert!(day(2027, 1, 31) < day(2027, 2, 1));
        assert!(day(2027, 12, 31) < day(2028, 1, 1));
    }

    #[test]
    fn written_as_year_month_day() {
        assert_eq!(day(2027, 1, 3).to_string(), "2027-01-03");
        assert_eq!("2027-01-03".parse(), Ok(day(2027, 1, 3)));
        for bad in [
            "",
            "2027-1-3",
            "2027-02-30",
            "2027-01-03 ",
            "+027-01-03",
            "2027/01/03",
            "2027-01-é",
        ] {
            assert!(bad.parse::<Day>().is_err(), "{bad:?}");
        }
    }
}
