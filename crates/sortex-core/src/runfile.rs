//! The run directory and its description file `run.json`.
//!
//! ```text
//! <Ausgabeverzeichnis>/
//!   20261205-1336-a1b2/
//!     export/      single PDFs
//!     quellen/     copies of the stack PDFs
//!     run.json     sources + state of every page + exported documents
//!                  (+ upload record)
//!     bericht.csv  list of the documents (file, date, keywords, pages)
//!     geloeschte-seiten.pdf   all deleted pages, only if there are any
//! ```
//!
//! The same JSON format is used for "Datei speichern" and for the autosave.

use crate::export::{self, ExportedDoc};
use crate::model::{Category, Page, Project, Source};
use anyhow::{Context, Result, bail};
use chrono::{Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const FORMAT: &str = "sortex-run";
pub const FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RunFile {
    pub format: String,
    pub version: u32,
    #[serde(default)]
    pub run_id: Option<String>,
    pub saved: String,
    pub sources: Vec<RunSource>,
    pub pages: Vec<RunPage>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exported: Vec<String>,
    /// Details of the exported documents, used by "Export prüfen".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub documents: Vec<RunDocument>,
    /// Number of pages in `geloeschte-seiten.pdf` (0 = no such file).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub deleted_pages: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uploads: Vec<UploadRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RunSource {
    /// Relative to the JSON file when inside its directory, else absolute.
    pub file: String,
    pub page_count: u32,
    pub scan_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RunPage {
    pub source: usize,
    pub page: u32,
    pub category: Category,
    #[serde(default)]
    pub rotation: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub blank_detected: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_rotation: Option<u16>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub moved: bool,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RunDocument {
    pub file: String,
    pub date: Option<NaiveDate>,
    pub keywords: Vec<String>,
    /// Stamp numbers of the pages (position in the paper stack).
    pub pages: Vec<usize>,
}

pub const REPORT_FILE: &str = "bericht.csv";
pub const DELETED_FILE: &str = "geloeschte-seiten.pdf";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UploadRecord {
    pub upload_id: String,
    pub tag: String,
    pub at: String,
    pub documents: usize,
}

impl RunFile {
    pub fn from_project(project: &Project, json_path: &Path, run_id: Option<String>) -> Self {
        let base = json_path.parent().map(Path::to_path_buf).unwrap_or_default();
        RunFile {
            format: FORMAT.into(),
            version: FORMAT_VERSION,
            run_id,
            saved: Local::now().to_rfc3339(),
            sources: project
                .sources
                .iter()
                .map(|s| RunSource {
                    file: relative_or_absolute(&s.path, &base),
                    page_count: s.page_count,
                    scan_date: s.scan_date,
                })
                .collect(),
            pages: project
                .pages
                .iter()
                .map(|p| RunPage {
                    source: p.source,
                    page: p.page,
                    category: p.category,
                    rotation: p.rotation,
                    date: p.date,
                    keywords: p.keywords.clone(),
                    blank_detected: p.blank_detected,
                    suggested_rotation: p.suggested_rotation,
                    moved: p.moved,
                })
                .collect(),
            exported: vec![],
            documents: vec![],
            deleted_pages: 0,
            uploads: vec![],
        }
    }

    /// Rebuild the project. Source files are looked up relative to the JSON
    /// file first.
    pub fn to_project(&self, json_path: &Path) -> Result<Project> {
        let base = json_path.parent().map(Path::to_path_buf).unwrap_or_default();
        let mut sources = Vec::new();
        for s in &self.sources {
            let p = PathBuf::from(&s.file);
            let path = if p.is_absolute() { p } else { base.join(p) };
            if !path.exists() {
                bail!("Quelldatei {} nicht gefunden", path.display());
            }
            sources.push(Source { path, page_count: s.page_count, scan_date: s.scan_date });
        }
        let mut pages = Vec::new();
        for p in &self.pages {
            let Some(src) = sources.get(p.source) else { bail!("Seite verweist auf unbekannte Quelle") };
            if p.page >= src.page_count {
                bail!("Seite {} gibt es in {} nicht", p.page + 1, src.path.display());
            }
            pages.push(Page {
                source: p.source,
                page: p.page,
                category: p.category,
                rotation: p.rotation,
                date: p.date,
                keywords: p.keywords.clone(),
                blank_detected: p.blank_detected,
                suggested_rotation: p.suggested_rotation,
                moved: p.moved,
            });
        }
        Ok(Project::from_parts(sources, pages))
    }

    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path).with_context(|| format!("{} lässt sich nicht lesen", path.display()))?;
        let rf: RunFile = serde_json::from_str(&text).context("Die Datei ist keine gültige Sortex-Beschreibung")?;
        if rf.format != FORMAT {
            bail!("Die Datei ist keine Sortex-Beschreibung");
        }
        if rf.version > FORMAT_VERSION {
            bail!("Die Datei stammt von einer neueren Sortex-Version");
        }
        Ok(rf)
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }
}

fn relative_or_absolute(path: &Path, base: &Path) -> String {
    match path.strip_prefix(base) {
        Ok(rel) if !base.as_os_str().is_empty() => rel.to_string_lossy().into_owned(),
        _ => path.to_string_lossy().into_owned(),
    }
}

pub fn new_run_id() -> String {
    let suffix: u16 = rand::random();
    format!("{}-{:04x}", Local::now().format("%Y%m%d-%H%M"), suffix)
}

#[derive(Debug, Clone)]
pub struct RunResult {
    pub run_id: String,
    pub run_dir: PathBuf,
    pub export_dir: PathBuf,
    pub json_path: PathBuf,
    pub documents: Vec<ExportedDoc>,
}

/// Extract: create the run directory, write the single PDFs, copy the
/// sources and write `run.json` (which then refers to the copies).
pub fn extract(project: &Project, output_root: &Path, progress: impl FnMut(usize, usize)) -> Result<RunResult> {
    let run_id = new_run_id();
    let run_dir = output_root.join(&run_id);
    if run_dir.exists() {
        bail!("Das Run-Verzeichnis {} gibt es schon", run_dir.display());
    }
    let export_dir = run_dir.join("export");
    let planned = export::plan(project, |_| false);
    let documents = export::export_documents(project, &export_dir, progress)?;
    let deleted_pages = export::export_deleted(project, &run_dir.join(DELETED_FILE))?;
    let copies = export::copy_sources(project, &run_dir.join("quellen"))?;
    let mut copied = project.clone();
    for (s, p) in copied.sources.iter_mut().zip(copies) {
        s.path = p;
    }
    let json_path = run_dir.join("run.json");
    let mut rf = RunFile::from_project(&copied, &json_path, Some(run_id.clone()));
    rf.exported = documents.iter().map(|d| d.file_name.clone()).collect();
    rf.documents = documents
        .iter()
        .zip(&planned)
        .map(|(d, p)| RunDocument {
            file: d.file_name.clone(),
            date: p.date,
            keywords: p.keywords.clone(),
            pages: p.numbers.clone(),
        })
        .collect();
    rf.deleted_pages = deleted_pages;
    rf.save(&json_path)?;
    let mut report = planned.clone();
    for (r, d) in report.iter_mut().zip(&documents) {
        r.file_name = d.file_name.clone();
    }
    std::fs::write(run_dir.join(REPORT_FILE), export::report_csv(&report))?;
    Ok(RunResult { run_id, run_dir, export_dir, json_path, documents })
}

/// Result of comparing a run directory with its `run.json`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Verification {
    pub expected_documents: usize,
    pub found_documents: usize,
    pub expected_pages: usize,
    pub found_pages: usize,
    pub problems: Vec<String>,
}

impl Verification {
    pub fn ok(&self) -> bool {
        self.problems.is_empty()
    }
}

/// Find the run.json for a path the user picked: the run directory, its
/// `export` directory or the run.json itself.
pub fn find_run_json(path: &Path) -> Option<PathBuf> {
    if path.is_file() {
        return Some(path.to_path_buf());
    }
    let direct = path.join("run.json");
    if direct.exists() {
        return Some(direct);
    }
    run_json_for_export_dir(path)
}

/// Check that every document listed in run.json exists in `export/` with the
/// expected number of pages, and that there are no other PDFs.
pub fn verify(json_path: &Path) -> Result<Verification> {
    let rf = RunFile::load(json_path)?;
    let run_dir = json_path.parent().map(Path::to_path_buf).unwrap_or_default();
    let export_dir = run_dir.join("export");
    let mut v = Verification::default();
    if rf.documents.is_empty() && rf.exported.is_empty() {
        bail!("{} beschreibt keinen extrahierten Durchlauf", json_path.display());
    }
    let expected: Vec<(String, Option<usize>)> = if rf.documents.is_empty() {
        // older run.json: only the names are known
        rf.exported.iter().map(|f| (f.clone(), None)).collect()
    } else {
        rf.documents.iter().map(|d| (d.file.clone(), Some(d.pages.len()))).collect()
    };
    v.expected_documents = expected.len();
    for (file, pages) in &expected {
        v.expected_pages += pages.unwrap_or(0);
        let path = export_dir.join(file);
        if !path.exists() {
            v.problems.push(format!("{file}: Datei fehlt"));
            continue;
        }
        v.found_documents += 1;
        match export::page_count(&path) {
            Ok(n) => {
                v.found_pages += n;
                if let Some(p) = pages {
                    if *p != n {
                        v.problems.push(format!("{file}: erwartet {p} Seiten, gefunden {n}"));
                    }
                }
            }
            Err(e) => v.problems.push(format!("{file}: {e:#}")),
        }
    }
    if rf.documents.is_empty() {
        v.expected_pages = v.found_pages;
    }
    let names: std::collections::HashSet<String> = expected.iter().map(|(f, _)| f.to_lowercase()).collect();
    if let Ok(entries) = std::fs::read_dir(&export_dir) {
        let mut extra: Vec<String> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.to_lowercase().ends_with(".pdf") && !names.contains(&n.to_lowercase()))
            .collect();
        extra.sort();
        for n in extra {
            v.problems.push(format!("{n}: unerwartete Datei im Export"));
        }
    }
    if rf.deleted_pages > 0 {
        let path = run_dir.join(DELETED_FILE);
        match export::page_count(&path) {
            Ok(n) if n == rf.deleted_pages => {}
            Ok(n) => v.problems.push(format!("{DELETED_FILE}: erwartet {} Seiten, gefunden {n}", rf.deleted_pages)),
            Err(_) => v.problems.push(format!("{DELETED_FILE}: Datei fehlt")),
        }
    }
    Ok(v)
}

/// If `dir` is the export directory of a run, return the run.json next to it.
pub fn run_json_for_export_dir(dir: &Path) -> Option<PathBuf> {
    let json = dir.parent()?.join("run.json");
    (dir.file_name()? == "export" && json.exists()).then_some(json)
}

/// Remember an upload in the run.json of a run.
pub fn record_upload(json_path: &Path, record: UploadRecord) -> Result<()> {
    let mut rf = RunFile::load(json_path)?;
    rf.uploads.push(record);
    rf.save(json_path)
}
