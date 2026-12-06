//! Import of project files of the old Visual PDF Splitter.
//!
//! The old program kept one JSON file per scanned PDF:
//!
//! ```json
//! {
//!   "filename": "/scans/2023-01-28_Dokumente.pdf",
//!   "numpages": 3,
//!   "physicalPages": [1, 3, 2],
//!   "pages": {
//!     "1": {"state": "FIRSTPAGE", "date": "2023-01-12", "keywords": ["Stadtwerke"], "rotationangle": 0},
//!     "2": {"state": "SUBSEQUENTPAGE", "date": null, "keywords": [], "rotationangle": 90},
//!     "3": {"state": "DELETE", "date": null, "keywords": [], "rotationangle": 0}
//!   }
//! }
//! ```
//!
//! * `pages` is keyed by the **physical** page number (1-based) in the PDF,
//! * `physicalPages[i]` is the physical page shown at position `i + 1`
//!   (pages could be moved),
//! * `rotationangle` is clockwise, like Sortex' rotation,
//! * the states `UNKNOWN` (also spelled `UNKOWN`), `DELETE`, `FIRSTPAGE` and
//!   `SUBSEQUENTPAGE` map to Undefined, Delete, First and Follow.
//!
//! The import becomes a project with one stack; the old file is never
//! written back.

use crate::model::{Category, Page, Project, Source};
use anyhow::{Context, Result, bail};
use chrono::NaiveDate;
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
pub struct LegacyProject {
    pub filename: String,
    pub numpages: u32,
    #[serde(default, rename = "physicalPages")]
    pub physical_pages: Option<Vec<u32>>,
    pub pages: BTreeMap<String, LegacyPage>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LegacyPage {
    pub state: String,
    #[serde(default)]
    pub date: Option<String>,
    #[serde(default)]
    pub keywords: Vec<String>,
    #[serde(default, rename = "rotationangle")]
    pub rotation: i64,
}

/// Summary shown after the import.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImportSummary {
    pub pages: usize,
    pub first: usize,
    pub deleted: usize,
    pub undefined: usize,
    pub moved: usize,
}

/// Does this JSON look like a project file of the Visual PDF Splitter?
pub fn is_legacy_json(value: &Value) -> bool {
    value.get("format").is_none()
        && value.get("filename").is_some_and(Value::is_string)
        && value.get("numpages").is_some()
        && value.get("pages").is_some_and(Value::is_object)
}

/// Read the file; `Ok(None)` if it is not an old project file.
pub fn load(path: &Path) -> Result<Option<LegacyProject>> {
    let text = std::fs::read_to_string(path).with_context(|| format!("{} lässt sich nicht lesen", path.display()))?;
    let value: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(_) => return Ok(None),
    };
    if !is_legacy_json(&value) {
        return Ok(None);
    }
    let lp: LegacyProject =
        serde_json::from_value(value).context("Die Projektdatei des Visual PDF Splitter ist beschädigt")?;
    Ok(Some(lp))
}

/// File name of the PDF as stored (may be a Windows path from another machine).
pub fn pdf_file_name(stored: &str) -> &str {
    stored.rsplit(['/', '\\']).next().unwrap_or(stored)
}

/// Where the PDF of an old project might be, in order:
/// the stored path, the stored file name next to the JSON file, and a PDF
/// with the same name as the JSON file.
pub fn pdf_candidates(json_path: &Path, stored: &str) -> Vec<PathBuf> {
    let dir = json_path.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut list = vec![PathBuf::from(stored)];
    let name = pdf_file_name(stored);
    if !name.is_empty() {
        list.push(dir.join(name));
    }
    list.push(json_path.with_extension("pdf"));
    list.push(json_path.with_extension("PDF"));
    list
}

pub fn find_pdf(json_path: &Path, stored: &str) -> Option<PathBuf> {
    pdf_candidates(json_path, stored).into_iter().find(|p| p.is_file())
}

fn category(state: &str) -> Result<Category> {
    Ok(match state.trim().to_ascii_uppercase().as_str() {
        "UNKNOWN" | "UNKOWN" => Category::Undefined,
        "DELETE" => Category::Delete,
        "FIRSTPAGE" => Category::First,
        "SUBSEQUENTPAGE" => Category::Follow,
        other => bail!("Unbekannter Seitenstatus „{other}“"),
    })
}

impl LegacyProject {
    /// Build a project with the PDF as its only stack. `source` must describe
    /// the found PDF (page count read from the file).
    pub fn to_project(&self, source: Source) -> Result<(Project, ImportSummary)> {
        let n = self.numpages;
        if source.page_count != n {
            bail!(
                "{} hat {} Seiten, das alte Projekt beschreibt {} Seiten",
                source.path.display(),
                source.page_count,
                n
            );
        }
        let order: Vec<u32> = match &self.physical_pages {
            Some(o) if !o.is_empty() => o.clone(),
            _ => (1..=n).collect(),
        };
        let mut seen = HashSet::new();
        if order.len() != n as usize || !order.iter().all(|&p| p >= 1 && p <= n && seen.insert(p)) {
            bail!("Die Seitenreihenfolge im alten Projekt ist ungültig");
        }
        let mut summary = ImportSummary::default();
        let mut pages = Vec::with_capacity(n as usize);
        for (pos, &phys) in order.iter().enumerate() {
            let mut page = Page::new(0, phys - 1);
            if let Some(lp) = self.pages.get(&phys.to_string()) {
                page.category = category(&lp.state)?;
                page.rotation = (lp.rotation.rem_euclid(360) / 90 * 90) as u16;
                if page.category == Category::First {
                    page.date = match lp.date.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                        Some(d) => Some(
                            NaiveDate::parse_from_str(d, "%Y-%m-%d")
                                .with_context(|| format!("Ungültiges Datum „{d}“ auf Seite {phys}"))?,
                        ),
                        None => None,
                    };
                    page.keywords =
                        lp.keywords.iter().map(|k| k.trim().to_string()).filter(|k| !k.is_empty()).collect();
                }
            }
            match page.category {
                Category::First => summary.first += 1,
                Category::Delete => summary.deleted += 1,
                Category::Undefined => summary.undefined += 1,
                Category::Follow => {}
            }
            if phys as usize != pos + 1 {
                summary.moved += 1;
            }
            pages.push(page);
        }
        summary.pages = pages.len();
        Ok((Project::from_parts(vec![source], pages), summary))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn src(n: u32) -> Source {
        Source { path: "/x/scan.pdf".into(), page_count: n, scan_date: None }
    }

    fn sample() -> Value {
        json!({
            "filename": "z:\\canon\\Dokumentbearbeitung\\2023-01-28_Dokumente.pdf",
            "numpages": 4,
            "physicalPages": [1, 3, 2, 4],
            "pages": {
                "1": {"state": "FIRSTPAGE", "date": "2023-01-12", "keywords": ["Stadtwerke", "Strom"], "rotationangle": 0},
                "2": {"state": "SUBSEQUENTPAGE", "date": null, "keywords": [], "rotationangle": 270},
                "3": {"state": "FIRSTPAGE", "date": "2022-12-01", "keywords": ["Bank"], "rotationangle": 90},
                "4": {"state": "UNKOWN", "date": null, "keywords": [], "rotationangle": 0}
            }
        })
    }

    #[test]
    fn detects_old_format_only() {
        assert!(is_legacy_json(&sample()));
        assert!(!is_legacy_json(&json!({"format": "sortex-run", "filename": "a", "numpages": 1, "pages": {}})));
        assert!(!is_legacy_json(&json!({"pages": []})));
    }

    #[test]
    fn converts_order_states_and_rotation() {
        let lp: LegacyProject = serde_json::from_value(sample()).unwrap();
        let (p, s) = lp.to_project(src(4)).unwrap();
        let phys: Vec<u32> = p.pages.iter().map(|p| p.page).collect();
        assert_eq!(phys, vec![0, 2, 1, 3]);
        let cats: Vec<Category> = p.pages.iter().map(|p| p.category).collect();
        assert_eq!(cats, vec![Category::First, Category::First, Category::Follow, Category::Undefined]);
        assert_eq!(p.pages[0].date, NaiveDate::from_ymd_opt(2023, 1, 12));
        assert_eq!(p.pages[0].keywords, vec!["Stadtwerke", "Strom"]);
        assert_eq!(p.pages[1].rotation, 90);
        assert_eq!(p.pages[2].rotation, 270);
        assert_eq!(s, ImportSummary { pages: 4, first: 2, deleted: 0, undefined: 1, moved: 2 });
        let docs = p.documents();
        assert_eq!(docs.len(), 2);
        assert_eq!(docs[1].rows, vec![1, 2, 3]);
    }

    #[test]
    fn missing_order_means_identity_and_page_count_is_checked() {
        let mut v = sample();
        v.as_object_mut().unwrap().remove("physicalPages");
        let lp: LegacyProject = serde_json::from_value(v).unwrap();
        let (p, _) = lp.to_project(src(4)).unwrap();
        assert_eq!(p.pages.iter().map(|p| p.page).collect::<Vec<_>>(), vec![0, 1, 2, 3]);
        assert!(lp.to_project(src(5)).is_err());
    }

    #[test]
    fn rejects_broken_order() {
        let mut v = sample();
        v["physicalPages"] = json!([1, 1, 2, 4]);
        let lp: LegacyProject = serde_json::from_value(v).unwrap();
        assert!(lp.to_project(src(4)).is_err());
    }

    #[test]
    fn finds_pdf_next_to_json() {
        let dir = tempfile::tempdir().unwrap();
        let json = dir.path().join("projekt.json");
        std::fs::write(dir.path().join("2023-01-28_Dokumente.pdf"), b"%PDF").unwrap();
        let found = find_pdf(&json, "z:\\canon\\2023-01-28_Dokumente.pdf").unwrap();
        assert_eq!(found, dir.path().join("2023-01-28_Dokumente.pdf"));
        // same name as the JSON file
        std::fs::write(dir.path().join("projekt.pdf"), b"%PDF").unwrap();
        assert_eq!(find_pdf(&json, "/weg/anders.pdf").unwrap(), dir.path().join("projekt.pdf"));
        assert_eq!(pdf_file_name("/a/b/c.pdf"), "c.pdf");
    }

    #[test]
    fn loads_file_and_ignores_sortex_files() {
        let dir = tempfile::tempdir().unwrap();
        let old = dir.path().join("alt.json");
        std::fs::write(&old, sample().to_string()).unwrap();
        assert!(load(&old).unwrap().is_some());
        let new = dir.path().join("run.json");
        std::fs::write(&new, r#"{"format":"sortex-run","version":1,"saved":"","sources":[],"pages":[]}"#).unwrap();
        assert!(load(&new).unwrap().is_none());
    }
}
