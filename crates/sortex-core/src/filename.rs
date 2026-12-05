//! The file name scheme shared by export and upload.
//!
//! `JJJJ-MM-TT_keyword1_keyword2[_vN].pdf`
//!
//! * date: 4-digit year, 2-digit month and day, separated by `-`
//! * keywords separated by `_`
//! * inside a keyword letters (umlauts included), digits and `-` are kept,
//!   every other character (space, `_`, `&`, …) becomes `+`; runs of `+`
//!   collapse to one
//! * an optional last element `vN` (N ≥ 2) is a counter for equal names and
//!   never a keyword
//! * on upload `+` turns back into a space

use chrono::NaiveDate;

/// Make a keyword safe for the file name.
pub fn sanitize_keyword(keyword: &str) -> String {
    let mut out = String::new();
    for ch in keyword.trim().chars() {
        if ch.is_alphanumeric() || ch == '-' {
            out.push(ch);
        } else if !out.ends_with('+') {
            out.push('+');
        }
    }
    out.trim_matches('+').to_string()
}

/// The keyword as it will appear in Paperless after a round trip through the
/// file name (`+` → space).
pub fn normalize_keyword(keyword: &str) -> String {
    sanitize_keyword(keyword).replace('+', " ")
}

/// Split the user input of the keyword cell (comma separated) into keywords.
pub fn split_keywords(input: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in input.split(',') {
        let k = part.split_whitespace().collect::<Vec<_>>().join(" ");
        if k.is_empty() {
            continue;
        }
        if !out.iter().any(|e| e.to_lowercase() == k.to_lowercase()) {
            out.push(k);
        }
    }
    out
}

fn is_counter(element: &str) -> Option<u32> {
    let rest = element.strip_prefix('v')?;
    if rest.is_empty() || !rest.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    rest.parse().ok()
}

/// Build the file name stem (without `.pdf`).
pub fn build_stem(date: NaiveDate, keywords: &[String], counter: u32) -> String {
    let mut stem = date.format("%Y-%m-%d").to_string();
    for k in keywords {
        let s = sanitize_keyword(k);
        if s.is_empty() {
            continue;
        }
        // A keyword that looks like a counter would be misread on upload.
        let s = if is_counter(&s).is_some() { format!("{s}+") } else { s };
        stem.push('_');
        stem.push_str(&s);
    }
    if counter >= 2 {
        stem.push_str(&format!("_v{counter}"));
    }
    stem
}

/// Build a file name; `taken` decides whether a name is already used and the
/// counter is increased until it is free.
pub fn build_unique_name(
    date: NaiveDate,
    keywords: &[String],
    mut taken: impl FnMut(&str) -> bool,
) -> String {
    let mut counter = 1;
    loop {
        let name = format!("{}.pdf", build_stem(date, keywords, counter));
        if !taken(&name.to_lowercase()) {
            return name;
        }
        counter = if counter == 1 { 2 } else { counter + 1 };
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedName {
    pub date: NaiveDate,
    /// Keywords as they go to Paperless (`+` already turned into spaces).
    pub keywords: Vec<String>,
    pub counter: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum NameError {
    #[error("keine PDF-Datei")]
    NotPdf,
    #[error("kein gültiges Datum JJJJ-MM-TT am Anfang")]
    BadDate,
}

/// Parse a file name like `2026-12-05_Versicherung_Allianz.pdf`.
pub fn parse_name(file_name: &str) -> Result<ParsedName, NameError> {
    let stem = match file_name.rsplit_once('.') {
        Some((stem, ext)) if ext.eq_ignore_ascii_case("pdf") => stem,
        _ => return Err(NameError::NotPdf),
    };
    let mut parts = stem.split('_');
    let date_part = parts.next().unwrap_or_default();
    let well_formed = date_part.len() == 10
        && date_part.char_indices().all(|(i, c)| {
            if i == 4 || i == 7 {
                c == '-'
            } else {
                c.is_ascii_digit()
            }
        });
    if !well_formed {
        return Err(NameError::BadDate);
    }
    let date = NaiveDate::parse_from_str(date_part, "%Y-%m-%d").map_err(|_| NameError::BadDate)?;
    let mut rest: Vec<&str> = parts.filter(|p| !p.is_empty()).collect();
    let mut counter = None;
    if let Some(last) = rest.last() {
        if let Some(n) = is_counter(last) {
            counter = Some(n);
            rest.pop();
        }
    }
    let keywords = rest
        .into_iter()
        .map(|p| p.replace('+', " ").trim().to_string())
        .filter(|k| !k.is_empty())
        .collect();
    Ok(ParsedName { date, keywords, counter })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn sanitizes() {
        assert_eq!(sanitize_keyword("Max Mustermann"), "Max+Mustermann");
        assert_eq!(sanitize_keyword("Müller & Söhne"), "Müller+Söhne");
        assert_eq!(sanitize_keyword("Kfz-Steuer"), "Kfz-Steuer");
        assert_eq!(sanitize_keyword("a_b"), "a+b");
        assert_eq!(sanitize_keyword("  (Straße)  "), "Straße");
        assert_eq!(normalize_keyword("Müller & Söhne"), "Müller Söhne");
    }

    #[test]
    fn splits() {
        assert_eq!(
            split_keywords(" Versicherung,  Allianz ,, Kfz  Haftpflicht, allianz"),
            vec!["Versicherung", "Allianz", "Kfz Haftpflicht"]
        );
    }

    #[test]
    fn builds_and_parses() {
        let kws = vec!["Versicherung".to_string(), "Max Mustermann".to_string()];
        let stem = build_stem(d("2026-12-05"), &kws, 1);
        assert_eq!(stem, "2026-12-05_Versicherung_Max+Mustermann");
        let p = parse_name(&format!("{stem}.pdf")).unwrap();
        assert_eq!(p.date, d("2026-12-05"));
        assert_eq!(p.keywords, vec!["Versicherung", "Max Mustermann"]);
        assert_eq!(p.counter, None);
    }

    #[test]
    fn counter() {
        let kws = vec!["Rechnung".to_string()];
        let mut used = vec!["2026-01-01_rechnung.pdf".to_string()];
        let n = build_unique_name(d("2026-01-01"), &kws, |n| used.iter().any(|u| u == n));
        assert_eq!(n, "2026-01-01_Rechnung_v2.pdf");
        used.push(n.to_lowercase());
        let n = build_unique_name(d("2026-01-01"), &kws, |n| used.iter().any(|u| u == n));
        assert_eq!(n, "2026-01-01_Rechnung_v3.pdf");
        let p = parse_name(&n).unwrap();
        assert_eq!(p.keywords, vec!["Rechnung"]);
        assert_eq!(p.counter, Some(3));
    }

    #[test]
    fn keyword_like_counter_is_protected() {
        let kws = vec!["v2".to_string()];
        let stem = build_stem(d("2026-01-01"), &kws, 1);
        assert_eq!(stem, "2026-01-01_v2+");
        assert_eq!(parse_name(&format!("{stem}.pdf")).unwrap().keywords, vec!["v2"]);
    }

    #[test]
    fn rejects() {
        assert_eq!(parse_name("foo.txt"), Err(NameError::NotPdf));
        assert_eq!(parse_name("2026_foo.pdf"), Err(NameError::BadDate));
        assert_eq!(parse_name("2026-13-40_foo.pdf"), Err(NameError::BadDate));
        assert_eq!(parse_name("20261205_foo.pdf"), Err(NameError::BadDate));
        assert_eq!(parse_name("2026_12_05_foo.pdf"), Err(NameError::BadDate));
        assert_eq!(parse_name("2026-1-5_foo.pdf"), Err(NameError::BadDate));
        assert!(parse_name("2026-12-05.pdf").unwrap().keywords.is_empty());
        assert!(parse_name("2026-12-05_A.PDF").is_ok());
    }
}
