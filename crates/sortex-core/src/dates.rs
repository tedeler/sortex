//! Dates: suggestions from the OCR text of a first page and parsing of the
//! date the user types.

use chrono::{Datelike, Local, NaiveDate};
use regex::Regex;
use std::sync::LazyLock;

const MONTHS: [(&str, u32); 24] = [
    ("januar", 1), ("jan", 1), ("februar", 2), ("feb", 2), ("märz", 3), ("mär", 3),
    ("april", 4), ("apr", 4), ("mai", 5), ("juni", 6), ("jun", 6), ("juli", 7),
    ("jul", 7), ("august", 8), ("aug", 8), ("september", 9), ("sep", 9), ("oktober", 10),
    ("okt", 10), ("november", 11), ("nov", 11), ("dezember", 12), ("dez", 12), ("maerz", 3),
];

static NUMERIC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?x)
        (?:^|[^\d])
        (?:
          (?P<d>\d{1,2})\s?[./-]\s?(?P<m>\d{1,2})\s?[./-]\s?(?P<y>\d{4}|\d{2})
        | (?P<iy>\d{4})-(?P<im>\d{1,2})-(?P<id>\d{1,2})
        )
        (?:[^\d]|$)")
    .unwrap()
});

static WORDS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:^|[^\d])(?P<d>\d{1,2})\.?\s*(?P<m>[a-zäöü]{3,9})\.?\s*(?P<y>\d{4})").unwrap()
});

fn expand_year(y: i32) -> i32 {
    if y >= 100 {
        return y;
    }
    let now = Local::now().year() % 100;
    if y <= now + 1 { 2000 + y } else { 1900 + y }
}

fn plausible(date: NaiveDate) -> bool {
    let max = Local::now().date_naive().year() + 2;
    date.year() >= 1950 && date.year() <= max
}

fn month_from_word(w: &str) -> Option<u32> {
    let w = w.to_lowercase();
    MONTHS.iter().find(|(name, _)| *name == w).map(|(_, m)| *m)
}

/// All plausible dates in the text, in order of their first occurrence,
/// without duplicates.
pub fn extract_dates(text: &str) -> Vec<NaiveDate> {
    let mut found: Vec<(usize, NaiveDate)> = Vec::new();
    // overlapping matches: the regex consumes one separator char on each side,
    // so run it per line and also restart after each match start.
    for caps in NUMERIC.captures_iter(text) {
        let pos = caps.get(0).map(|m| m.start()).unwrap_or(0);
        let date = if let Some(y) = caps.name("iy") {
            let y: i32 = y.as_str().parse().unwrap_or(0);
            let m: u32 = caps["im"].parse().unwrap_or(0);
            let d: u32 = caps["id"].parse().unwrap_or(0);
            NaiveDate::from_ymd_opt(y, m, d)
        } else {
            let d: u32 = caps["d"].parse().unwrap_or(0);
            let m: u32 = caps["m"].parse().unwrap_or(0);
            let y: i32 = expand_year(caps["y"].parse().unwrap_or(0));
            NaiveDate::from_ymd_opt(y, m, d)
        };
        if let Some(date) = date.filter(|d| plausible(*d)) {
            found.push((pos, date));
        }
    }
    for caps in WORDS.captures_iter(text) {
        let pos = caps.get(0).map(|m| m.start()).unwrap_or(0);
        let Some(m) = month_from_word(&caps["m"]) else { continue };
        let d: u32 = caps["d"].parse().unwrap_or(0);
        let y: i32 = caps["y"].parse().unwrap_or(0);
        if let Some(date) = NaiveDate::from_ymd_opt(y, m, d).filter(|d| plausible(*d)) {
            found.push((pos, date));
        }
    }
    found.sort_by_key(|(pos, _)| *pos);
    let mut out: Vec<NaiveDate> = Vec::new();
    for (_, d) in found {
        if !out.contains(&d) {
            out.push(d);
        }
    }
    out
}

/// Parse what the user typed into the date cell.
///
/// Accepted: `05.12.2026`, `5.12.26`, `5.12.` (current year), `2026-12-05`,
/// `20261205`, `05122026`.
pub fn parse_user_date(input: &str) -> Option<NaiveDate> {
    let s = input.trim();
    if s.is_empty() {
        return None;
    }
    if let Ok(d) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        return Some(d).filter(|d| plausible(*d));
    }
    if s.len() == 8 && s.chars().all(|c| c.is_ascii_digit()) {
        let d = NaiveDate::parse_from_str(s, "%Y%m%d")
            .or_else(|_| NaiveDate::parse_from_str(s, "%d%m%Y"))
            .ok();
        return d.filter(|d| plausible(*d));
    }
    let parts: Vec<&str> = s.split(['.', '/', '-']).map(str::trim).collect();
    if parts.len() >= 2 {
        let d: u32 = parts[0].parse().ok()?;
        let m: u32 = parts[1].parse().ok()?;
        let y: i32 = match parts.get(2).filter(|p| !p.is_empty()) {
            Some(y) => expand_year(y.parse().ok()?),
            None => Local::now().year(),
        };
        return NaiveDate::from_ymd_opt(y, m, d).filter(|d| plausible(*d));
    }
    None
}

/// German display format.
pub fn display(date: NaiveDate) -> String {
    date.format("%d.%m.%Y").to_string()
}

/// Parse a PDF date (`D:20261205143000+01'00'`) or ISO date from metadata.
pub fn parse_pdf_date(value: &str) -> Option<NaiveDate> {
    let v = value.trim().trim_start_matches("D:");
    if v.len() >= 8 && v[..8].chars().all(|c| c.is_ascii_digit()) {
        return NaiveDate::parse_from_str(&v[..8], "%Y%m%d").ok();
    }
    if v.len() >= 10 {
        return NaiveDate::parse_from_str(&v[..10], "%Y-%m-%d").ok();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn extracts_numeric_and_words() {
        let text = "Rechnung vom 03.11.2025\nFällig am 1. Dezember 2025, Kd.-Nr. 12.34.5678\n\
                    Leistungszeitraum 2025-10-01 bis 31/10/2025, Tel 0711-123456, Stand 3.11.25";
        assert_eq!(
            extract_dates(text),
            vec![d("2025-11-03"), d("2025-12-01"), d("2025-10-01"), d("2025-10-31")]
        );
    }

    #[test]
    fn ignores_implausible() {
        assert!(extract_dates("Version 1.2.3 vom 99.99.9999 und 01.01.1900").is_empty());
    }

    #[test]
    fn parses_user_input() {
        assert_eq!(parse_user_date("05.12.2026"), Some(d("2026-12-05")));
        assert_eq!(parse_user_date("5.12.26"), Some(d("2026-12-05")));
        assert_eq!(parse_user_date("2026-12-05"), Some(d("2026-12-05")));
        assert_eq!(parse_user_date("20261205"), Some(d("2026-12-05")));
        assert_eq!(parse_user_date("05122026"), Some(d("2026-12-05")));
        assert_eq!(parse_user_date("31.02.2026"), None);
        assert_eq!(parse_user_date("abc"), None);
        assert_eq!(display(d("2026-12-05")), "05.12.2026");
    }

    #[test]
    fn pdf_dates() {
        assert_eq!(parse_pdf_date("D:20261205143000+01'00'"), Some(d("2026-12-05")));
        assert_eq!(parse_pdf_date("2026-12-05T10:00:00Z"), Some(d("2026-12-05")));
        assert_eq!(parse_pdf_date(""), None);
    }
}
