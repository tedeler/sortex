//! The bridge between QML and the Rust core.
//!
//! QML talks to one `Backend` object. Rows of the page table travel as JSON;
//! after every change the backend diffs the row JSON and only sends the rows
//! that changed (`rowsChanged`), or everything (`pagesReset`) when the number
//! of rows changed. Long work (analysis, rendering, export, upload, network)
//! runs in threads and comes back through `qt_thread().queue(..)`.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(bool, busy)]
        #[qproperty(QString, busy_text)]
        #[qproperty(f64, progress)]
        #[qproperty(i32, page_count)]
        #[qproperty(i32, document_count)]
        #[qproperty(i32, incomplete_count)]
        #[qproperty(i32, deleted_count)]
        #[qproperty(bool, can_export)]
        #[qproperty(QString, export_hint)]
        #[qproperty(bool, can_undo)]
        #[qproperty(bool, can_redo)]
        #[qproperty(bool, dirty)]
        #[qproperty(i32, analysed_count)]
        #[qproperty(i32, connection_state)]
        #[qproperty(QString, connection_text)]
        #[qproperty(QString, theme)]
        #[qproperty(QString, project_title)]
        #[qproperty(QString, version)]
        #[qproperty(QString, upload_dir)]
        #[qproperty(QString, upload_summary)]
        #[qproperty(QString, upload_warning)]
        #[qproperty(bool, uploading)]
        #[qproperty(i32, upload_failed_count)]
        #[qproperty(QString, last_run_dir)]
        #[qproperty(bool, keyring_available)]
        #[qproperty(QString, recent_files)]
        type Backend = super::BackendRust;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qsignal]
        fn pages_reset(self: Pin<&mut Backend>);
        #[qsignal]
        fn rows_changed(self: Pin<&mut Backend>, json: QString);
        #[qsignal]
        fn large_image_ready(self: Pin<&mut Backend>, row: i32, url: QString);
        #[qsignal]
        fn message(self: Pin<&mut Backend>, kind: QString, text: QString);
        #[qsignal]
        fn scan_dates_needed(self: Pin<&mut Backend>, json: QString);
        #[qsignal]
        fn extract_finished(self: Pin<&mut Backend>, run_dir: QString, count: i32);
        #[qsignal]
        fn upload_items_reset(self: Pin<&mut Backend>, json: QString);
        #[qsignal]
        fn upload_item_changed(self: Pin<&mut Backend>, index: i32, json: QString);
        #[qsignal]
        fn upload_tags_ready(self: Pin<&mut Backend>, json: QString);
        #[qsignal]
        fn update_result(self: Pin<&mut Backend>, json: QString);
        #[qsignal]
        fn connection_tested(self: Pin<&mut Backend>, ok: bool, text: QString);
        /// An old Visual PDF Splitter project was opened, but its PDF was not found.
        #[qsignal]
        fn legacy_pdf_needed(self: Pin<&mut Backend>, json_url: QString, pdf_name: QString);

        #[qinvokable]
        fn start(self: Pin<&mut Backend>);
        #[qinvokable]
        fn pages_json(self: Pin<&mut Backend>) -> QString;
        #[qinvokable]
        fn load_stacks(self: Pin<&mut Backend>, urls: QString) -> QString;
        #[qinvokable]
        fn add_stacks(self: Pin<&mut Backend>, urls: QString) -> QString;
        #[qinvokable]
        fn load_project(self: Pin<&mut Backend>, url: QString) -> QString;
        #[qinvokable]
        fn import_legacy(self: Pin<&mut Backend>, json_url: QString, pdf_url: QString) -> QString;
        #[qinvokable]
        fn save_project(self: Pin<&mut Backend>, url: QString) -> QString;
        #[qinvokable]
        fn current_save_path(self: &Backend) -> QString;
        #[qinvokable]
        fn close_project(self: Pin<&mut Backend>);
        #[qinvokable]
        fn set_category(self: Pin<&mut Backend>, rows: QString, category: QString);
        #[qinvokable]
        fn rotate(self: Pin<&mut Backend>, rows: QString, delta: i32);
        #[qinvokable]
        fn accept_rotation(self: Pin<&mut Backend>, rows: QString);
        #[qinvokable]
        fn accept_all_rotations(self: Pin<&mut Backend>) -> i32;
        #[qinvokable]
        fn set_date(self: Pin<&mut Backend>, rows: QString, text: QString) -> QString;
        #[qinvokable]
        fn set_keywords(self: Pin<&mut Backend>, rows: QString, text: QString) -> QString;
        #[qinvokable]
        fn cell_text(self: &Backend, row: i32, column: i32) -> QString;
        #[qinvokable]
        fn paste_cells(self: Pin<&mut Backend>, rows: QString, column: i32, text: QString) -> QString;
        #[qinvokable]
        fn clear_cells(self: Pin<&mut Backend>, rows: QString, column: i32);
        #[qinvokable]
        fn date_suggestions(self: &Backend, row: i32) -> QString;
        #[qinvokable]
        fn keyword_suggestions(self: &Backend, prefix: QString, exclude: QString) -> QString;
        #[qinvokable]
        fn new_keywords(self: &Backend, text: QString) -> QString;
        #[qinvokable]
        fn confirm_keywords(self: Pin<&mut Backend>, text: QString);
        #[qinvokable]
        fn undo(self: Pin<&mut Backend>);
        #[qinvokable]
        fn redo(self: Pin<&mut Backend>);
        #[qinvokable]
        fn step(self: &Backend, from: i32, dir: i32, skip_deleted: bool) -> i32;
        #[qinvokable]
        fn next_incomplete(self: &Backend, from: i32) -> i32;
        #[qinvokable]
        fn first_problem_row(self: &Backend) -> i32;
        #[qinvokable]
        fn request_large(self: Pin<&mut Backend>, row: i32) -> QString;
        #[qinvokable]
        fn large_neighbors(self: Pin<&mut Backend>, row: i32) -> QString;
        #[qinvokable]
        fn set_scan_date(self: Pin<&mut Backend>, source: i32, text: QString) -> QString;
        #[qinvokable]
        fn move_source(self: Pin<&mut Backend>, source: i32, dir: i32);
        #[qinvokable]
        fn move_source_to(self: Pin<&mut Backend>, source: i32, target: i32);
        #[qinvokable]
        fn move_rows(self: Pin<&mut Backend>, rows: QString, dir: i32) -> QString;
        #[qinvokable]
        fn move_rows_to(self: Pin<&mut Backend>, rows: QString, target: i32) -> QString;
        #[qinvokable]
        fn export_plan(self: &Backend) -> QString;
        #[qinvokable]
        fn verify_run(self: &Backend, url: QString) -> QString;
        #[qinvokable]
        fn clear_recent_files(self: Pin<&mut Backend>);
        #[qinvokable]
        fn sources_json(self: &Backend) -> QString;
        #[qinvokable]
        fn extract(self: Pin<&mut Backend>);
        #[qinvokable]
        fn settings_json(self: &Backend) -> QString;
        #[qinvokable]
        fn save_settings(self: Pin<&mut Backend>, json: QString) -> QString;
        #[qinvokable]
        fn test_connection(self: Pin<&mut Backend>, url: QString, token: QString);
        #[qinvokable]
        fn check_connection(self: Pin<&mut Backend>);
        #[qinvokable]
        fn scan_upload_dir(self: Pin<&mut Backend>, url: QString);
        #[qinvokable]
        fn start_upload(self: Pin<&mut Backend>, only_failed: bool);
        #[qinvokable]
        fn list_upload_tags(self: Pin<&mut Backend>);
        #[qinvokable]
        fn revert_upload(self: Pin<&mut Backend>, tag_id: i32, tag_name: QString);
        #[qinvokable]
        fn check_updates(self: Pin<&mut Backend>);
        #[qinvokable]
        fn install_update(self: Pin<&mut Backend>);
        #[qinvokable]
        fn relaunch(self: &Backend);
        #[qinvokable]
        fn autosave(self: Pin<&mut Backend>);
        #[qinvokable]
        fn autosave_info(self: &Backend) -> QString;
        #[qinvokable]
        fn restore_autosave(self: Pin<&mut Backend>) -> QString;
        #[qinvokable]
        fn discard_autosave(self: Pin<&mut Backend>);
        #[qinvokable]
        fn url_to_path(self: &Backend, url: QString) -> QString;
        #[qinvokable]
        fn path_to_url(self: &Backend, path: QString) -> QString;
    }

    impl cxx_qt::Threading for Backend {}
}

use core::pin::Pin;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use serde_json::{Value, json};
use sortex_core::analysis::{self, PageAnalysis};
use sortex_core::model::{Category, Project, Source};
use sortex_core::paperless::{self, TaskState};
use sortex_core::runfile::{self, RunFile, UploadRecord};
use sortex_core::settings::{self, Settings};
use sortex_core::{dates, export, filename, legacy, log, update, uploadsrc};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

type Key = (PathBuf, u32);

#[derive(Clone)]
struct UploadRow {
    path: PathBuf,
    relative: String,
    title: String,
    date: Option<chrono::NaiveDate>,
    keywords: Vec<String>,
    /// "invalid", "ready", "sending", "processing", "done", "duplicate", "failed"
    state: String,
    detail: String,
    task: Option<String>,
}

impl UploadRow {
    fn json(&self) -> Value {
        json!({
            "relative": self.relative,
            "date": self.date.map(dates::display).unwrap_or_default(),
            "keywords": self.keywords.join(", "),
            "status": self.state,
            "detail": self.detail,
        })
    }
}

#[derive(Default)]
struct State {
    project: Project,
    settings: Settings,
    token: Option<String>,
    /// Keywords known from Paperless (or its cache) plus confirmed new ones.
    keywords: Vec<String>,
    texts: HashMap<Key, String>,
    thumbs: HashMap<Key, PathBuf>,
    large: HashMap<Key, PathBuf>,
    renderer: Option<Arc<LargeRenderer>>,
    row_json: Vec<String>,
    /// Send all rows on the next refresh, even if their number did not change
    /// (a new project, or closing one: 0 rows before and after the clear).
    force_reset: bool,
    save_path: Option<PathBuf>,
    generation: u64,
    autosave_pending: bool,
    upload_rows: Vec<UploadRow>,
    upload_tag: Option<String>,
    upload_run_json: Option<PathBuf>,
    upload_generation: u64,
    /// Debian package of the newer release found by the last update check.
    update_asset: Option<update::Asset>,
    update_installing: bool,
}

pub struct BackendRust {
    busy: bool,
    busy_text: QString,
    progress: f64,
    page_count: i32,
    document_count: i32,
    incomplete_count: i32,
    deleted_count: i32,
    can_export: bool,
    export_hint: QString,
    can_undo: bool,
    can_redo: bool,
    dirty: bool,
    analysed_count: i32,
    connection_state: i32,
    connection_text: QString,
    theme: QString,
    project_title: QString,
    version: QString,
    upload_dir: QString,
    upload_summary: QString,
    upload_warning: QString,
    uploading: bool,
    upload_failed_count: i32,
    last_run_dir: QString,
    keyring_available: bool,
    recent_files: QString,
    st: State,
}

impl Default for BackendRust {
    fn default() -> Self {
        let settings = Settings::load();
        BackendRust {
            busy: false,
            busy_text: QString::default(),
            progress: -1.0,
            page_count: 0,
            document_count: 0,
            incomplete_count: 0,
            deleted_count: 0,
            can_export: false,
            export_hint: QString::from("Noch keine Stapel geladen"),
            can_undo: false,
            can_redo: false,
            dirty: false,
            analysed_count: 0,
            connection_state: 0,
            connection_text: QString::from("Paperless: wird geprüft …"),
            theme: QString::from(settings.theme.as_str()),
            project_title: QString::default(),
            version: QString::from(sortex_core::VERSION),
            upload_dir: QString::from(settings.last_run_dir.as_str()),
            upload_summary: QString::default(),
            upload_warning: QString::default(),
            uploading: false,
            upload_failed_count: 0,
            last_run_dir: QString::from(settings.last_run_dir.as_str()),
            keyring_available: true,
            recent_files: QString::from(serde_json::to_string(&settings.recent_files).unwrap_or_default().as_str()),
            st: State { settings, keywords: settings::load_keyword_cache(), ..Default::default() },
        }
    }
}

fn qs(s: impl AsRef<str>) -> QString {
    QString::from(s.as_ref())
}

fn url_to_path(url: &str) -> PathBuf {
    let s = url.trim();
    let s = s.strip_prefix("file://").unwrap_or(s);
    PathBuf::from(percent_decode(s))
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("zz");
            if let Ok(v) = u8::from_str_radix(hex, 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn path_to_url(p: &Path) -> String {
    let mut out = String::from("file://");
    for b in p.to_string_lossy().bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn parse_rows(rows: &QString) -> Vec<usize> {
    serde_json::from_str::<Vec<i64>>(&rows.to_string())
        .unwrap_or_default()
        .into_iter()
        .filter(|r| *r >= 0)
        .map(|r| r as usize)
        .collect()
}

fn key_of(project: &Project, row: usize) -> Option<Key> {
    let p = project.pages.get(row)?;
    Some((project.sources.get(p.source)?.path.clone(), p.page))
}

/// "1–3, 7, 9–10" for a list of page numbers.
fn compact_numbers(nums: &[usize]) -> String {
    let mut parts: Vec<String> = vec![];
    let mut i = 0;
    while i < nums.len() {
        let mut j = i;
        while j + 1 < nums.len() && nums[j + 1] == nums[j] + 1 {
            j += 1;
        }
        parts.push(if j > i { format!("{}–{}", nums[i], nums[j]) } else { nums[i].to_string() });
        i = j + 1;
    }
    parts.join(", ")
}

fn new_upload_id() -> String {
    runfile::new_run_id()
}

/// Path of the rendered large image of `key`, if it exists (memory or disk).
fn cached_large(st: &mut State, key: &Key) -> Option<PathBuf> {
    if let Some(p) = st.large.get(key) {
        return Some(p.clone());
    }
    let path = analysis::large_path(&analysis::cache_dir_for(&settings::cache_dir(), &key.0), key.1);
    if path.exists() {
        st.large.insert(key.clone(), path.clone());
        return Some(path);
    }
    None
}

/// Background rendering of large page images. A few worker threads take jobs
/// from one queue; every page change replaces the queue with the current page
/// first and its neighbours after it, so stale prefetches of pages the user
/// already left are dropped instead of delaying the page they look at now.
struct LargeRenderer {
    state: Mutex<RenderQueue>,
    wake: Condvar,
}

#[derive(Default)]
struct RenderQueue {
    jobs: std::collections::VecDeque<(Key, PathBuf)>,
    running: HashSet<Key>,
}

impl LargeRenderer {
    fn start(qt: cxx_qt::CxxQtThread<qobject::Backend>) -> Arc<Self> {
        let r = Arc::new(LargeRenderer { state: Mutex::new(RenderQueue::default()), wake: Condvar::new() });
        let workers = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).clamp(2, 3);
        for _ in 0..workers {
            let r = r.clone();
            let qt = qt.clone();
            std::thread::spawn(move || r.work(qt));
        }
        r
    }

    fn replace_queue(&self, jobs: Vec<(Key, PathBuf)>) {
        let mut q = self.state.lock().unwrap();
        q.jobs.clear();
        for job in jobs {
            if !q.running.contains(&job.0) {
                q.jobs.push_back(job);
            }
        }
        drop(q);
        self.wake.notify_all();
    }

    fn work(&self, qt: cxx_qt::CxxQtThread<qobject::Backend>) {
        // MuPDF documents are not `Send`: every worker keeps its own.
        let mut docs: HashMap<PathBuf, mupdf::Document> = HashMap::new();
        loop {
            let (key, out) = {
                let mut q = self.state.lock().unwrap();
                loop {
                    if let Some(job) = q.jobs.pop_front() {
                        q.running.insert(job.0.clone());
                        break job;
                    }
                    q = self.wake.wait(q).unwrap();
                }
            };
            let ok = out.exists() || {
                if !docs.contains_key(&key.0) {
                    if docs.len() > 8 {
                        docs.clear();
                    }
                    if let Ok(d) = analysis::open(&key.0) {
                        docs.insert(key.0.clone(), d);
                    }
                }
                docs.get(&key.0).is_some_and(|d| analysis::render_png(d, key.1, analysis::LARGE_SIZE, &out).is_ok())
            };
            self.state.lock().unwrap().running.remove(&key);
            if !ok {
                continue;
            }
            let sent = qt.queue(move |mut b| {
                let st = b.as_mut().st();
                st.large.insert(key.clone(), out.clone());
                let rows: Vec<i32> = (0..st.project.pages.len())
                    .filter(|&r| key_of(&st.project, r).as_ref() == Some(&key))
                    .map(|r| r as i32)
                    .collect();
                for r in rows {
                    b.as_mut().large_image_ready(r, qs(path_to_url(&out)));
                }
            });
            if sent.is_err() {
                return; // the backend is gone
            }
        }
    }
}

impl qobject::Backend {
    fn st(self: Pin<&mut Self>) -> &mut State {
        &mut self.rust_mut().get_mut().st
    }

    fn toast(mut self: Pin<&mut Self>, kind: &str, text: &str) {
        match kind {
            "error" => log::error(text),
            "warning" => log::warn(text),
            _ => log::info(text),
        }
        self.as_mut().message(qs(kind), qs(text));
    }

    // ------------------------------------------------------------- rows

    fn row_value(
        st: &State,
        row: usize,
        doc_no: &HashMap<usize, usize>,
        complete: &HashSet<usize>,
        moved: &[bool],
    ) -> Value {
        let p = &st.project;
        let page = &p.pages[row];
        let src = &p.sources[page.source];
        let key = (src.path.clone(), page.page);
        let owner = p.owner_of(row);
        let stack_label = format!(
            "{}  ·  {}",
            src.file_name(),
            src.scan_date.map(|d| format!("Scan {}", dates::display(d))).unwrap_or_else(|| "Scan-Datum fehlt".into())
        );
        json!({
            "row": row,
            "num": p.original_number(row),
            // moved away from its place in the paper stack; `num` stays the original position
            "moved": moved.get(row).copied().unwrap_or(false),
            "source": page.source,
            "srcPath": src.path.to_string_lossy(),
            // section key: index, path and page count of the stack, then its label (separated by U+001F)
            "stack": format!("{:02}\u{1f}{}\u{1f}{}\u{1f}{}", page.source, src.path.to_string_lossy(), src.page_count, stack_label),
            "srcPage": page.page + 1,
            "category": page.category.as_str(),
            "rot": page.rotation,
            "suggested": page.suggested_rotation.map(|r| r as i32).unwrap_or(-1),
            "blank": page.blank_detected,
            "date": if page.category == Category::First { page.date.map(dates::display).unwrap_or_default() } else { String::new() },
            "keywords": if page.category == Category::First { page.keywords.join(", ") } else { String::new() },
            "thumb": st.thumbs.get(&key).map(|t| path_to_url(t)).unwrap_or_default(),
            "docNo": doc_no.get(&owner.unwrap_or(usize::MAX)).copied().unwrap_or(0),
            "complete": complete.contains(&row),
        })
    }

    /// Recompute row JSON, send the differences and update the counters.
    fn refresh(mut self: Pin<&mut Self>, mark_dirty: bool) {
        let (reset, changed, stats) = {
            let st = self.as_mut().st();
            let docs = st.project.documents();
            let doc_no: HashMap<usize, usize> = docs.iter().enumerate().map(|(i, d)| (d.first_row, i + 1)).collect();
            let complete: HashSet<usize> = docs.iter().filter(|d| d.is_complete()).map(|d| d.first_row).collect();
            let moved = st.project.moved_rows();
            let rows: Vec<String> = (0..st.project.pages.len())
                .map(|r| Self::row_value(&*st, r, &doc_no, &complete, &moved).to_string())
                .collect();
            let reset = std::mem::take(&mut st.force_reset) || rows.len() != st.row_json.len();
            let mut changed = Vec::new();
            if !reset {
                for (i, r) in rows.iter().enumerate() {
                    if *r != st.row_json[i] {
                        changed.push(r.clone());
                    }
                }
            }
            st.row_json = rows;
            if mark_dirty {
                st.autosave_pending = true;
            }
            let issues = st.project.issues();
            let incomplete = docs.iter().filter(|d| !d.is_complete()).count();
            let missing_scan = st.project.sources.iter().filter(|s| s.scan_date.is_none()).count();
            let hint = if st.project.is_empty() {
                "Noch keine Stapel geladen".to_string()
            } else if issues.is_empty() {
                format!("{} Dokumente bereit zum Extrahieren", docs.len())
            } else {
                let mut parts = vec![];
                if incomplete > 0 {
                    parts.push(format!("{incomplete} erste Seite(n) ohne Datum oder Keywords"));
                }
                if missing_scan > 0 {
                    parts.push(format!("{missing_scan} Stapel ohne Scan-Datum"));
                }
                if docs.is_empty() {
                    parts.push("keine Dokumente".into());
                }
                parts.join(", ")
            };
            let deleted = st.project.pages.iter().filter(|p| p.category == Category::Delete).count();
            let title = match st.project.sources.len() {
                0 => String::new(),
                1 => st.project.sources[0].file_name(),
                n => format!("{} + {} weitere", st.project.sources[0].file_name(), n - 1),
            };
            (
                reset,
                changed,
                (
                    st.project.pages.len() as i32,
                    docs.len() as i32,
                    incomplete as i32,
                    deleted as i32,
                    issues.is_empty() && !st.project.is_empty(),
                    hint,
                    st.project.can_undo(),
                    st.project.can_redo(),
                    title,
                ),
            )
        };
        let (pages, docs, incomplete, deleted, can_export, hint, can_undo, can_redo, title) = stats;
        self.as_mut().set_page_count(pages);
        self.as_mut().set_document_count(docs);
        self.as_mut().set_incomplete_count(incomplete);
        self.as_mut().set_deleted_count(deleted);
        self.as_mut().set_can_export(can_export);
        self.as_mut().set_export_hint(qs(hint));
        self.as_mut().set_can_undo(can_undo);
        self.as_mut().set_can_redo(can_redo);
        self.as_mut().set_project_title(qs(title));
        if mark_dirty {
            self.as_mut().set_dirty(true);
        }
        if reset {
            self.as_mut().pages_reset();
        } else if !changed.is_empty() {
            let payload = format!("[{}]", changed.join(","));
            self.as_mut().rows_changed(qs(payload));
        }
    }

    pub fn pages_json(self: Pin<&mut Self>) -> QString {
        let st = self.st();
        qs(format!("[{}]", st.row_json.join(",")))
    }

    pub fn start(mut self: Pin<&mut Self>) {
        let ok = keyring_probe();
        self.as_mut().set_keyring_available(ok.is_ok());
        match ok {
            Ok(token) => self.as_mut().st().token = token,
            Err(e) => {
                self.as_mut().toast(
                    "warning",
                    &format!("Der Schlüsselbund ist nicht erreichbar ({e}). Der API-Token gilt nur bis zum Beenden."),
                );
            }
        }
        self.as_mut().refresh(false);
        self.as_mut().check_connection();
    }

    // ------------------------------------------------------------- loading

    fn install_project(mut self: Pin<&mut Self>, project: Project, detect: bool, save_path: Option<PathBuf>) {
        let (jobs, generation, cache_root) = {
            let st = self.as_mut().st();
            st.project = project;
            st.save_path = save_path;
            st.row_json.clear();
            st.force_reset = true;
            st.generation += 1;
            let jobs: Vec<(PathBuf, u32)> =
                st.project.sources.iter().map(|s| (s.path.clone(), s.page_count)).collect();
            (jobs, st.generation, settings::cache_dir())
        };
        self.as_mut().set_analysed_count(0);
        self.as_mut().set_dirty(false);
        self.as_mut().refresh(false);
        let missing = self.missing_scan_dates();
        if missing != "[]" {
            self.as_mut().scan_dates_needed(qs(missing));
        }
        self.as_mut().start_analysis(jobs, generation, cache_root, detect);
    }

    fn missing_scan_dates(&self) -> String {
        let st = &self.rust().st;
        let list: Vec<Value> = st
            .project
            .sources
            .iter()
            .enumerate()
            .filter(|(_, s)| s.scan_date.is_none())
            .map(|(i, s)| {
                let suggestion = std::fs::metadata(&s.path)
                    .and_then(|m| m.modified())
                    .ok()
                    .map(|t| dates::display(chrono::DateTime::<chrono::Local>::from(t).date_naive()))
                    .unwrap_or_default();
                json!({"source": i, "name": s.file_name(), "suggestion": suggestion})
            })
            .collect();
        Value::Array(list).to_string()
    }

    fn start_analysis(self: Pin<&mut Self>, jobs: Vec<(PathBuf, u32)>, generation: u64, cache_root: PathBuf, detect: bool) {
        let sensitivity = self.rust().st.settings.blank_sensitivity;
        let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).clamp(1, 4);
        let mut work: Vec<Vec<(PathBuf, u32)>> = vec![Vec::new(); threads];
        let mut i = 0;
        for (path, count) in &jobs {
            for page in 0..*count {
                work[i % threads].push((path.clone(), page));
                i += 1;
            }
        }
        for chunk in work.into_iter().filter(|w| !w.is_empty()) {
            let qt = self.qt_thread();
            let cache_root = cache_root.clone();
            std::thread::spawn(move || {
                let mut docs: HashMap<PathBuf, mupdf::Document> = HashMap::new();
                let mut batch: Vec<(Key, Option<(PageAnalysis, PathBuf)>)> = Vec::new();
                let mut last = Instant::now();
                let total = chunk.len();
                for (n, (path, page)) in chunk.into_iter().enumerate() {
                    if !docs.contains_key(&path) {
                        match analysis::open(&path) {
                            Ok(d) => {
                                docs.insert(path.clone(), d);
                            }
                            Err(_) => {
                                batch.push(((path, page), None));
                                continue;
                            }
                        }
                    }
                    let doc = &docs[&path];
                    let cache = analysis::cache_dir_for(&cache_root, &path);
                    let r = analysis::analyse_cached(doc, &cache, page).ok();
                    batch.push(((path, page), r));
                    if last.elapsed() > Duration::from_millis(250) || n + 1 == total {
                        last = Instant::now();
                        let items = std::mem::take(&mut batch);
                        let ok = qt.queue(move |mut b| {
                            if b.rust().st.generation != generation {
                                return;
                            }
                            let count = items.len() as i32;
                            {
                                let st = b.as_mut().st();
                                for ((path, page), r) in items {
                                    let Some((a, thumb)) = r else { continue };
                                    let rows: Vec<usize> = (0..st.project.pages.len())
                                        .filter(|&row| key_of(&st.project, row).is_some_and(|k| k.0 == path && k.1 == page))
                                        .collect();
                                    if detect {
                                        for row in rows {
                                            st.project.apply_detection(row, a.is_blank(sensitivity), a.suggested_rotation);
                                        }
                                    }
                                    st.thumbs.insert((path.clone(), page), thumb);
                                    st.texts.insert((path, page), a.text);
                                }
                            }
                            let done = b.rust().analysed_count + count;
                            b.as_mut().set_analysed_count(done);
                            b.as_mut().refresh(false);
                        });
                        if ok.is_err() {
                            return;
                        }
                    }
                }
            });
        }
    }

    /// Read the given PDF URLs as sources, sorted by file name.
    fn read_sources(mut self: Pin<&mut Self>, urls: &QString) -> Result<Vec<Source>, String> {
        let paths: Vec<PathBuf> =
            urls.to_string().lines().filter(|l| !l.trim().is_empty()).map(url_to_path).collect();
        if paths.is_empty() {
            return Err("Keine Dateien gewählt".into());
        }
        let mut sources = Vec::new();
        for p in &paths {
            match analysis::source_info(p) {
                Ok(info) if info.page_count > 0 => sources.push(Source { path: p.clone(), page_count: info.page_count, scan_date: info.scan_date }),
                Ok(_) => return Err(format!("{} enthält keine Seiten", p.display())),
                Err(e) => return Err(format!("{e:#}")),
            }
        }
        // default order: by file name (= usually scan time)
        sources.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
        if let Some(dir) = paths[0].parent() {
            let st = self.as_mut().st();
            st.settings.last_open_dir = dir.to_string_lossy().into_owned();
            let _ = st.settings.save();
        }
        Ok(sources)
    }

    /// Append stacks to the loaded ones (new stacks go to the end).
    pub fn add_stacks(mut self: Pin<&mut Self>, urls: QString) -> QString {
        if self.rust().st.project.is_empty() {
            return self.load_stacks(urls);
        }
        let sources = match self.as_mut().read_sources(&urls) {
            Ok(s) => s,
            Err(e) => return qs(e),
        };
        let wanted = sources.len();
        let (added, jobs, generation) = {
            let st = self.as_mut().st();
            let added = st.project.add_sources(sources);
            let jobs: Vec<(PathBuf, u32)> =
                added.iter().map(|&i| (st.project.sources[i].path.clone(), st.project.sources[i].page_count)).collect();
            (added, jobs, st.generation)
        };
        if added.is_empty() {
            return qs(if wanted == 1 { "Dieser Stapel ist schon geladen" } else { "Diese Stapel sind schon geladen" });
        }
        let pages: u32 = jobs.iter().map(|j| j.1).sum();
        log::info(format!("{} Stapel angefügt, {} Seiten", added.len(), pages));
        self.as_mut().refresh(true);
        let missing = self.missing_scan_dates();
        if missing != "[]" {
            self.as_mut().scan_dates_needed(qs(missing));
        }
        self.as_mut().start_analysis(jobs, generation, settings::cache_dir(), true);
        let skipped = wanted - added.len();
        let mut msg = format!("{} Stapel mit {} Seiten unten angefügt", added.len(), pages);
        if skipped > 0 {
            msg.push_str(&format!(" ({skipped} schon geladen)"));
        }
        self.as_mut().toast("info", &msg);
        QString::default()
    }

    pub fn load_stacks(mut self: Pin<&mut Self>, urls: QString) -> QString {
        let sources = match self.as_mut().read_sources(&urls) {
            Ok(s) => s,
            Err(e) => return qs(e),
        };
        let project = Project::new(sources);
        log::info(format!("{} Stapel geladen, {} Seiten", project.sources.len(), project.pages.len()));
        self.as_mut().install_project(project, true, None);
        QString::default()
    }

    pub fn load_project(mut self: Pin<&mut Self>, url: QString) -> QString {
        let path = url_to_path(&url.to_string());
        match legacy::load(&path) {
            Ok(Some(old)) => {
                let Some(pdf) = legacy::find_pdf(&path, &old.filename) else {
                    log::info(format!("PDF zum alten Projekt {} nicht gefunden: {}", path.display(), old.filename));
                    self.as_mut().legacy_pdf_needed(qs(path_to_url(&path)), qs(legacy::pdf_file_name(&old.filename)));
                    return QString::default();
                };
                return self.import_legacy_from(&path, &old, &pdf);
            }
            Ok(None) => {}
            Err(e) => return qs(format!("{e:#}")),
        }
        let project = match RunFile::load(&path).and_then(|rf| rf.to_project(&path)) {
            Ok(p) => p,
            Err(e) => {
                log::warn(format!("Beschreibung {} nicht ladbar: {e:#}", path.display()));
                return qs(format!("{e:#}"));
            }
        };
        log::info(format!("Beschreibung geladen: {} ({} Seiten)", path.display(), project.pages.len()));
        self.as_mut().add_recent(&path);
        self.as_mut().install_project(project, false, Some(path));
        QString::default()
    }

    /// Import an old Visual PDF Splitter project; `pdf_url` is the PDF the
    /// user picked after `legacy_pdf_needed`.
    pub fn import_legacy(self: Pin<&mut Self>, json_url: QString, pdf_url: QString) -> QString {
        let path = url_to_path(&json_url.to_string());
        let old = match legacy::load(&path) {
            Ok(Some(old)) => old,
            Ok(None) => return qs("Die Datei ist kein Projekt des Visual PDF Splitter"),
            Err(e) => return qs(format!("{e:#}")),
        };
        self.import_legacy_from(&path, &old, &url_to_path(&pdf_url.to_string()))
    }

    fn import_legacy_from(mut self: Pin<&mut Self>, path: &Path, old: &legacy::LegacyProject, pdf: &Path) -> QString {
        let source = match analysis::source_info(pdf) {
            Ok(info) => Source { path: pdf.to_path_buf(), page_count: info.page_count, scan_date: info.scan_date },
            Err(e) => return qs(format!("{e:#}")),
        };
        let (project, summary) = match old.to_project(source) {
            Ok(r) => r,
            Err(e) => {
                log::warn(format!("Altes Projekt {} nicht importierbar: {e:#}", path.display()));
                return qs(format!("{e:#}"));
            }
        };
        log::info(format!("Visual-PDF-Splitter-Projekt importiert: {} ({} Seiten, PDF {})", path.display(), summary.pages, pdf.display()));
        self.as_mut().add_recent(path);
        // never write the old file back: saving asks for a new Sortex description
        self.as_mut().install_project(project, false, None);
        self.as_mut().set_dirty(true);
        let mut msg = format!(
            "Altes Projekt importiert: {} Seiten, {} erste Seiten, {} gelöscht",
            summary.pages, summary.first, summary.deleted
        );
        if summary.undefined > 0 {
            msg.push_str(&format!(", {} ohne Status", summary.undefined));
        }
        msg.push_str(". Speichern legt eine Sortex-Beschreibung an.");
        self.as_mut().toast("info", &msg);
        QString::default()
    }

    fn add_recent(mut self: Pin<&mut Self>, path: &Path) {
        let list = {
            let st = self.as_mut().st();
            st.settings.add_recent(path);
            let _ = st.settings.save();
            serde_json::to_string(&st.settings.recent_files).unwrap_or_default()
        };
        self.as_mut().set_recent_files(qs(list));
    }

    pub fn clear_recent_files(mut self: Pin<&mut Self>) {
        {
            let st = self.as_mut().st();
            st.settings.recent_files.clear();
            let _ = st.settings.save();
        }
        self.as_mut().set_recent_files(qs("[]"));
    }

    pub fn save_project(mut self: Pin<&mut Self>, url: QString) -> QString {
        let path = if url.is_empty() {
            match self.rust().st.save_path.clone() {
                Some(p) => p,
                None => return qs("Kein Speicherort"),
            }
        } else {
            let mut p = url_to_path(&url.to_string());
            if p.extension().is_none() {
                p.set_extension("json");
            }
            p
        };
        let run_id = RunFile::load(&path).ok().and_then(|r| r.run_id);
        let rf = RunFile::from_project(&self.rust().st.project, &path, run_id);
        if let Err(e) = rf.save(&path) {
            return qs(format!("{e:#}"));
        }
        self.as_mut().st().save_path = Some(path.clone());
        self.as_mut().add_recent(&path);
        self.as_mut().set_dirty(false);
        let _ = std::fs::remove_file(settings::autosave_file());
        self.as_mut().toast("info", &format!("Gespeichert: {}", path.display()));
        QString::default()
    }

    pub fn current_save_path(&self) -> QString {
        qs(self.rust().st.save_path.as_ref().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default())
    }

    /// Close the current project and return to the state after program start:
    /// no stacks, no save path, empty undo history, no pending autosave and no
    /// queued renders for the old pages. Refused while the backend is busy
    /// (extracting), because that result belongs to the project.
    pub fn close_project(mut self: Pin<&mut Self>) {
        if self.rust().busy {
            let what = self.rust().busy_text.to_string();
            self.as_mut().toast("warning", &format!("Das Projekt lässt sich erst schließen, wenn das fertig ist: {what}"));
            return;
        }
        if let Some(r) = self.as_mut().st().renderer.clone() {
            r.replace_queue(Vec::new());
        }
        {
            let st = self.as_mut().st();
            st.autosave_pending = false;
            st.texts.clear();
            st.thumbs.clear();
            st.large.clear();
        }
        // a new generation also drops analysis results still on their way
        self.as_mut().install_project(Project::default(), false, None);
        let _ = std::fs::remove_file(settings::autosave_file());
        log::info("Projekt geschlossen");
    }

    // ------------------------------------------------------------- editing

    fn edit(mut self: Pin<&mut Self>, f: impl FnOnce(&mut Project) -> bool) -> bool {
        let changed = f(&mut self.as_mut().st().project);
        if changed {
            self.as_mut().refresh(true);
        }
        changed
    }

    pub fn set_category(self: Pin<&mut Self>, rows: QString, category: QString) {
        let rows = parse_rows(&rows);
        let Some(cat) = Category::parse(&category.to_string()) else { return };
        self.edit(|p| p.set_category(&rows, cat));
    }

    pub fn rotate(self: Pin<&mut Self>, rows: QString, delta: i32) {
        let rows = parse_rows(&rows);
        self.edit(|p| p.rotate(&rows, delta));
    }

    pub fn accept_rotation(self: Pin<&mut Self>, rows: QString) {
        let rows = parse_rows(&rows);
        self.edit(|p| p.accept_rotation(&rows));
    }

    pub fn accept_all_rotations(self: Pin<&mut Self>) -> i32 {
        let mut n = 0;
        self.edit(|p| {
            let rows = p.rows_with_rotation_suggestion();
            n = rows.len() as i32;
            p.accept_rotation(&rows)
        });
        n
    }

    pub fn set_date(self: Pin<&mut Self>, rows: QString, text: QString) -> QString {
        let rows = parse_rows(&rows);
        let t = text.to_string();
        let date = if t.trim().is_empty() {
            None
        } else {
            match dates::parse_user_date(&t) {
                Some(d) => Some(d),
                None => return qs(format!("„{}“ ist kein gültiges Datum (z. B. 05.12.2026)", t.trim())),
            }
        };
        self.edit(|p| p.set_date(&rows, date));
        QString::default()
    }

    pub fn set_keywords(self: Pin<&mut Self>, rows: QString, text: QString) -> QString {
        let rows = parse_rows(&rows);
        let kws = filename::split_keywords(&text.to_string());
        if let Some(bad) = kws.iter().find(|k| filename::sanitize_keyword(k).is_empty()) {
            return qs(format!("„{bad}“ enthält keine erlaubten Zeichen"));
        }
        self.edit(|p| p.set_keywords(&rows, &kws));
        QString::default()
    }

    pub fn cell_text(&self, row: i32, column: i32) -> QString {
        let p = &self.rust().st.project;
        let Some(page) = p.pages.get(row.max(0) as usize) else { return QString::default() };
        if page.category != Category::First {
            return QString::default();
        }
        let date = page.date.map(dates::display).unwrap_or_default();
        let kws = page.keywords.join(", ");
        qs(match column {
            1 => date,
            2 => kws,
            _ => format!("{date}\t{kws}"),
        })
    }

    pub fn paste_cells(mut self: Pin<&mut Self>, rows: QString, column: i32, text: QString) -> QString {
        let t = text.to_string();
        let t = t.lines().next().unwrap_or("").to_string();
        match column {
            1 => self.set_date(rows, qs(t.trim())),
            2 => self.set_keywords(rows, qs(t.trim())),
            _ => {
                let (d, k) = t.split_once('\t').unwrap_or((t.as_str(), ""));
                let e = self.as_mut().set_date(rows.clone(), qs(d.trim()));
                if !e.is_empty() {
                    return e;
                }
                self.set_keywords(rows, qs(k.trim()))
            }
        }
    }

    pub fn clear_cells(mut self: Pin<&mut Self>, rows: QString, column: i32) {
        if column != 2 {
            self.as_mut().set_date(rows.clone(), QString::default());
        }
        if column != 1 {
            self.as_mut().set_keywords(rows, QString::default());
        }
    }

    pub fn date_suggestions(&self, row: i32) -> QString {
        let st = &self.rust().st;
        let Some(key) = key_of(&st.project, row.max(0) as usize) else { return qs("[]") };
        let list: Vec<String> = st
            .texts
            .get(&key)
            .map(|t| dates::extract_dates(t).into_iter().take(8).map(dates::display).collect())
            .unwrap_or_default();
        qs(serde_json::to_string(&list).unwrap_or_default())
    }

    fn known_keywords(st: &State) -> Vec<String> {
        let mut all: Vec<String> = st.keywords.clone();
        for p in &st.project.pages {
            for k in &p.keywords {
                if !all.iter().any(|a| a.to_lowercase() == k.to_lowercase()) {
                    all.push(k.clone());
                }
            }
        }
        all.retain(|k| !k.starts_with(paperless::UPLOAD_TAG_PREFIX));
        all
    }

    pub fn keyword_suggestions(&self, prefix: QString, exclude: QString) -> QString {
        let st = &self.rust().st;
        let pre = prefix.to_string().trim().to_lowercase();
        if pre.is_empty() {
            return qs("[]");
        }
        let excl: Vec<String> = filename::split_keywords(&exclude.to_string()).into_iter().map(|k| k.to_lowercase()).collect();
        let all = Self::known_keywords(st);
        let mut starts: Vec<&String> = all.iter().filter(|k| k.to_lowercase().starts_with(&pre)).collect();
        let mut contains: Vec<&String> =
            all.iter().filter(|k| !k.to_lowercase().starts_with(&pre) && k.to_lowercase().contains(&pre)).collect();
        starts.sort_by_key(|k| k.to_lowercase());
        contains.sort_by_key(|k| k.to_lowercase());
        let list: Vec<&String> = starts
            .into_iter()
            .chain(contains)
            .filter(|k| !excl.contains(&k.to_lowercase()) && k.to_lowercase() != pre)
            .take(8)
            .collect();
        qs(serde_json::to_string(&list).unwrap_or_default())
    }

    /// Keywords of `text` that were never used before (compared in the form
    /// they will have in Paperless).
    pub fn new_keywords(&self, text: QString) -> QString {
        let st = &self.rust().st;
        let known: HashSet<String> =
            Self::known_keywords(st).iter().map(|k| filename::normalize_keyword(k).to_lowercase()).collect();
        let list: Vec<String> = filename::split_keywords(&text.to_string())
            .into_iter()
            .filter(|k| !known.contains(&filename::normalize_keyword(k).to_lowercase()))
            .collect();
        qs(serde_json::to_string(&list).unwrap_or_default())
    }

    pub fn confirm_keywords(mut self: Pin<&mut Self>, text: QString) {
        let st = self.as_mut().st();
        for k in filename::split_keywords(&text.to_string()) {
            if !st.keywords.iter().any(|e| e.to_lowercase() == k.to_lowercase()) {
                st.keywords.push(k);
            }
        }
    }

    pub fn undo(mut self: Pin<&mut Self>) {
        if self.as_mut().st().project.undo() {
            self.as_mut().refresh(true);
        }
    }

    pub fn redo(mut self: Pin<&mut Self>) {
        if self.as_mut().st().project.redo() {
            self.as_mut().refresh(true);
        }
    }

    pub fn step(&self, from: i32, dir: i32, skip_deleted: bool) -> i32 {
        self.rust().st.project.step(from.max(0) as usize, dir.signum(), skip_deleted) as i32
    }

    pub fn next_incomplete(&self, from: i32) -> i32 {
        self.rust().st.project.first_incomplete_row(from.max(0) as usize).map(|r| r as i32).unwrap_or(-1)
    }

    pub fn first_problem_row(&self) -> i32 {
        self.rust().st.project.first_incomplete_row(0).map(|r| r as i32).unwrap_or(-1)
    }

    /// URL of the large image of `row`, or "" when it is still being
    /// rendered (`largeImageReady` follows). Also queues the pages the user
    /// most likely looks at next, so that stepping through the table finds
    /// their images ready.
    pub fn request_large(mut self: Pin<&mut Self>, row: i32) -> QString {
        let row = row.max(0) as usize;
        let mut wanted = vec![row];
        {
            let p = &self.as_mut().st().project;
            let mut push = |r: usize| {
                if !wanted.contains(&r) {
                    wanted.push(r)
                }
            };
            // ↓/↑ skip deleted pages, Strg+↓/↑ do not; ↓ is the common case.
            let f1 = p.step(row, 1, true);
            let b1 = p.step(row, -1, true);
            let f2 = p.step(f1, 1, true);
            push(f1);
            push(b1);
            push(f2);
            push(p.step(row, 1, false));
            push(p.step(row, -1, false));
            push(p.step(f2, 1, true));
        }
        let mut jobs = Vec::new();
        let mut url = QString::default();
        for (i, r) in wanted.into_iter().enumerate() {
            let st = self.as_mut().st();
            let Some(key) = key_of(&st.project, r) else { continue };
            if let Some(path) = cached_large(st, &key) {
                if i == 0 {
                    url = qs(path_to_url(&path));
                }
                continue;
            }
            let out = analysis::large_path(&analysis::cache_dir_for(&settings::cache_dir(), &key.0), key.1);
            jobs.push((key, out));
        }
        let renderer = self.as_mut().renderer();
        renderer.replace_queue(jobs);
        url
    }

    /// Large images that are already rendered for the pages around `row`
    /// (JSON list of URLs), so that QML can decode them before they are shown.
    pub fn large_neighbors(mut self: Pin<&mut Self>, row: i32) -> QString {
        let row = row.max(0) as usize;
        let st = self.as_mut().st();
        let p = &st.project;
        let mut rows = Vec::new();
        let f1 = p.step(row, 1, true);
        for r in [f1, p.step(row, -1, true), p.step(f1, 1, true), p.step(row, 1, false), p.step(row, -1, false)] {
            if r != row && !rows.contains(&r) {
                rows.push(r);
            }
        }
        let mut urls = Vec::new();
        for r in rows {
            let Some(key) = key_of(&st.project, r) else { continue };
            if let Some(path) = cached_large(st, &key) {
                urls.push(Value::String(path_to_url(&path)));
            }
        }
        qs(Value::Array(urls).to_string())
    }

    fn renderer(mut self: Pin<&mut Self>) -> Arc<LargeRenderer> {
        if let Some(r) = &self.as_mut().st().renderer {
            return r.clone();
        }
        let r = LargeRenderer::start(self.qt_thread());
        self.as_mut().st().renderer = Some(r.clone());
        r
    }

    pub fn set_scan_date(self: Pin<&mut Self>, source: i32, text: QString) -> QString {
        let Some(date) = dates::parse_user_date(&text.to_string()) else {
            return qs(format!("„{}“ ist kein gültiges Datum", text.to_string().trim()));
        };
        self.edit(|p| p.set_scan_date(source.max(0) as usize, Some(date)));
        QString::default()
    }

    pub fn move_source(self: Pin<&mut Self>, source: i32, dir: i32) {
        self.edit(|p| p.move_source(source.max(0) as usize, dir.signum()));
    }

    pub fn move_source_to(self: Pin<&mut Self>, source: i32, target: i32) {
        if source < 0 {
            return;
        }
        self.edit(|p| p.move_source_to(source as usize, target.max(0) as usize));
    }

    pub fn move_rows(self: Pin<&mut Self>, rows: QString, dir: i32) -> QString {
        let rows = parse_rows(&rows);
        let mut moved = vec![];
        self.edit(|p| {
            moved = p.move_rows(&rows, dir.signum());
            !moved.is_empty()
        });
        qs(serde_json::to_string(&moved).unwrap_or_default())
    }

    pub fn move_rows_to(self: Pin<&mut Self>, rows: QString, target: i32) -> QString {
        let rows = parse_rows(&rows);
        let mut moved = vec![];
        self.edit(|p| {
            moved = p.move_rows_to(&rows, target.max(0) as usize);
            !moved.is_empty()
        });
        qs(serde_json::to_string(&moved).unwrap_or_default())
    }

    /// The documents as they would be extracted now (for the preview).
    pub fn export_plan(&self) -> QString {
        let p = &self.rust().st.project;
        let docs = export::plan(p, |_| false);
        let list: Vec<Value> = docs
            .iter()
            .enumerate()
            .map(|(i, d)| {
                json!({
                    "no": i + 1,
                    "file": d.file_name,
                    "date": d.date.map(dates::display).unwrap_or_default(),
                    "keywords": d.keywords.join(", "),
                    "pages": d.rows.len(),
                    "numbers": compact_numbers(&d.numbers),
                    "firstRow": d.first_row,
                    "complete": d.date.is_some() && !d.keywords.is_empty(),
                })
            })
            .collect();
        let deleted = p.pages.iter().filter(|pg| pg.category == Category::Delete).count();
        let exported: usize = docs.iter().map(|d| d.rows.len()).sum();
        let duplicates = docs.iter().filter(|d| d.file_name.trim_end_matches(".pdf").rsplit('_').next().is_some_and(|e| e.starts_with('v') && e[1..].parse::<u32>().is_ok_and(|n| n >= 2))).count();
        qs(json!({
            "documents": list,
            "pages": p.pages.len(),
            "exported": exported,
            "deleted": deleted,
            "duplicates": duplicates,
            "reordered": p.is_reordered(),
        })
        .to_string())
    }

    /// Compare a run directory with its run.json ("Export prüfen").
    pub fn verify_run(&self, url: QString) -> QString {
        let path = url_to_path(&url.to_string());
        let Some(json_path) = runfile::find_run_json(&path) else {
            return qs(json!({"error": format!("In {} gibt es keine run.json", path.display())}).to_string());
        };
        match runfile::verify(&json_path) {
            Ok(v) => {
                if v.ok() {
                    log::info(format!("Export geprüft: {} in Ordnung", json_path.display()));
                } else {
                    log::warn(format!("Export geprüft: {}: {}", json_path.display(), v.problems.join("; ")));
                }
                qs(json!({
                    "ok": v.ok(),
                    "runDir": json_path.parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default(),
                    "expectedDocuments": v.expected_documents,
                    "foundDocuments": v.found_documents,
                    "expectedPages": v.expected_pages,
                    "foundPages": v.found_pages,
                    "problems": v.problems,
                })
                .to_string())
            }
            Err(e) => qs(json!({"error": format!("{e:#}")}).to_string()),
        }
    }

    pub fn sources_json(&self) -> QString {
        let p = &self.rust().st.project;
        let list: Vec<Value> = p
            .sources
            .iter()
            .enumerate()
            .map(|(i, s)| {
                json!({"source": i, "name": s.file_name(), "pages": s.page_count,
                       "scanDate": s.scan_date.map(dates::display).unwrap_or_default()})
            })
            .collect();
        qs(Value::Array(list).to_string())
    }

    // ------------------------------------------------------------- extract

    pub fn extract(mut self: Pin<&mut Self>) {
        if self.rust().busy {
            return;
        }
        let project = self.rust().st.project.clone();
        if !project.can_export() {
            self.as_mut().toast("error", "Extrahieren ist erst möglich, wenn alle Seiten vollständig definiert sind.");
            return;
        }
        let out = PathBuf::from(&self.rust().st.settings.output_dir);
        self.as_mut().set_busy(true);
        self.as_mut().set_busy_text(qs("Extrahiere Dokumente …"));
        self.as_mut().set_progress(0.0);
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let qt2 = qt.clone();
            let result = runfile::extract(&project, &out, move |done, total| {
                let _ = qt2.queue(move |mut b| b.as_mut().set_progress(done as f64 / total.max(1) as f64));
            });
            let _ = qt.queue(move |mut b| {
                b.as_mut().set_busy(false);
                b.as_mut().set_progress(-1.0);
                match result {
                    Ok(r) => {
                        let export = r.export_dir.to_string_lossy().into_owned();
                        {
                            let st = b.as_mut().st();
                            st.settings.last_run_dir = export.clone();
                            let _ = st.settings.save();
                            st.autosave_pending = false;
                        }
                        let _ = std::fs::remove_file(settings::autosave_file());
                        b.as_mut().set_dirty(false);
                        b.as_mut().set_last_run_dir(qs(&export));
                        b.as_mut().set_upload_dir(qs(&export));
                        log::info(format!("{} Dokumente extrahiert nach {}", r.documents.len(), r.run_dir.display()));
                        b.as_mut().add_recent(&r.json_path);
                        let run_dir = r.run_dir.to_string_lossy().into_owned();
                        b.as_mut().extract_finished(qs(&run_dir), r.documents.len() as i32);
                    }
                    Err(e) => b.as_mut().toast("error", &format!("Extrahieren fehlgeschlagen: {e:#}")),
                }
            });
        });
    }

    // ------------------------------------------------------------- settings

    pub fn settings_json(&self) -> QString {
        let st = &self.rust().st;
        let mut v = serde_json::to_value(&st.settings).unwrap_or(Value::Null);
        v["hasToken"] = json!(st.token.as_ref().is_some_and(|t| !t.is_empty()));
        v["keyringAvailable"] = json!(self.rust().keyring_available);
        v["configFile"] = json!(settings::config_file().to_string_lossy());
        qs(v.to_string())
    }

    /// `json` holds the settings plus `token` (empty = unchanged) and
    /// `removeToken`.
    pub fn save_settings(mut self: Pin<&mut Self>, json: QString) -> QString {
        let v: Value = match serde_json::from_str(&json.to_string()) {
            Ok(v) => v,
            Err(e) => return qs(format!("Ungültige Einstellungen: {e}")),
        };
        let mut s: Settings = serde_json::from_value(v.clone()).unwrap_or_default();
        s.blank_sensitivity = s.blank_sensitivity.clamp(1, 10);
        if !["system", "light", "dark"].contains(&s.theme.as_str()) {
            s.theme = "system".into();
        }
        {
            let st = self.as_mut().st();
            s.last_run_dir = st.settings.last_run_dir.clone();
            s.last_open_dir = st.settings.last_open_dir.clone();
            s.recent_files = st.settings.recent_files.clone();
        }
        let token = v["token"].as_str().unwrap_or("").trim().to_string();
        let remove = v["removeToken"].as_bool().unwrap_or(false);
        let mut warning = String::new();
        if remove || !token.is_empty() {
            let new = if remove { String::new() } else { token };
            if let Err(e) = settings::store_token(&new) {
                warning = format!("Token konnte nicht im Schlüsselbund gespeichert werden ({e:#}); er gilt nur bis zum Beenden.");
            }
            self.as_mut().st().token = (!new.is_empty()).then_some(new);
        }
        if let Err(e) = s.save() {
            return qs(format!("{e:#}"));
        }
        let theme = s.theme.clone();
        self.as_mut().st().settings = s;
        self.as_mut().set_theme(qs(theme));
        if !warning.is_empty() {
            self.as_mut().toast("warning", &warning);
        }
        self.as_mut().check_connection();
        QString::default()
    }

    pub fn test_connection(self: Pin<&mut Self>, url: QString, token: QString) {
        let url = url.to_string();
        let mut token = token.to_string();
        if token.trim().is_empty() {
            token = self.rust().st.token.clone().unwrap_or_default();
        }
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let r = paperless::Client::new(&url, &token).and_then(|c| c.check());
            let _ = qt.queue(move |mut b| match r {
                Ok(()) => b.as_mut().connection_tested(true, qs("Verbindung steht")),
                Err(e) => b.as_mut().connection_tested(false, qs(format!("{e:#}"))),
            });
        });
    }

    pub fn check_connection(self: Pin<&mut Self>) {
        let url = self.rust().st.settings.paperless_url.clone();
        let token = self.rust().st.token.clone().unwrap_or_default();
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let r = paperless::Client::new(&url, &token).and_then(|c| c.tags());
            let _ = qt.queue(move |mut b| match r {
                Ok(tags) => {
                    let names: Vec<String> = tags
                        .into_iter()
                        .map(|t| t.name)
                        .filter(|n| !n.starts_with(paperless::UPLOAD_TAG_PREFIX))
                        .collect();
                    let _ = settings::save_keyword_cache(&names);
                    let count = names.len();
                    {
                        let st = b.as_mut().st();
                        for n in names {
                            if !st.keywords.iter().any(|k| k.to_lowercase() == n.to_lowercase()) {
                                st.keywords.push(n);
                            }
                        }
                    }
                    b.as_mut().set_connection_state(1);
                    b.as_mut().set_connection_text(qs(format!("Paperless verbunden · {count} Keywords")));
                }
                Err(e) => {
                    b.as_mut().set_connection_state(2);
                    let msg = format!("{e:#}");
                    let short = if msg.contains("Token") && msg.contains("Kein") {
                        "Paperless: kein API-Token – Einstellungen öffnen".to_string()
                    } else if msg.contains("ablehn") {
                        "Paperless: Token abgelehnt".to_string()
                    } else {
                        "Paperless nicht erreichbar · Keywords aus dem Zwischenspeicher".to_string()
                    };
                    b.as_mut().set_connection_text(qs(short));
                }
            });
        });
    }

    // ------------------------------------------------------------- upload

    fn upload_summary_text(rows: &[UploadRow]) -> (String, i32) {
        let count = |s: &str| rows.iter().filter(|r| r.state == s).count();
        let failed = count("failed");
        let mut parts = vec![format!("{} Dateien", rows.len())];
        for (s, label) in [
            ("ready", "bereit"),
            ("invalid", "Name ungültig"),
            ("sending", "werden übertragen"),
            ("processing", "in Verarbeitung"),
            ("done", "fertig"),
            ("duplicate", "Duplikat"),
            ("failed", "Fehler"),
        ] {
            let n = count(s);
            if n > 0 {
                parts.push(format!("{n} {label}"));
            }
        }
        (parts.join(" · "), failed as i32)
    }

    fn update_upload_summary(mut self: Pin<&mut Self>) {
        let (text, failed) = Self::upload_summary_text(&self.rust().st.upload_rows);
        self.as_mut().set_upload_summary(qs(text));
        self.as_mut().set_upload_failed_count(failed);
    }

    pub fn scan_upload_dir(mut self: Pin<&mut Self>, url: QString) {
        if self.rust().uploading {
            return;
        }
        let dir = url_to_path(&url.to_string());
        let items = match uploadsrc::scan(&dir) {
            Ok(i) => i,
            Err(e) => {
                self.as_mut().toast("error", &format!("{} lässt sich nicht lesen: {e}", dir.display()));
                return;
            }
        };
        let rows: Vec<UploadRow> = items
            .iter()
            .map(|i| match &i.parsed {
                Ok(p) => UploadRow {
                    path: i.path.clone(),
                    relative: i.relative.clone(),
                    title: i.title(),
                    date: Some(p.date),
                    keywords: p.keywords.clone(),
                    state: "ready".into(),
                    detail: String::new(),
                    task: None,
                },
                Err(e) => UploadRow {
                    path: i.path.clone(),
                    relative: i.relative.clone(),
                    title: i.title(),
                    date: None,
                    keywords: vec![],
                    state: "invalid".into(),
                    detail: e.clone(),
                    task: None,
                },
            })
            .collect();
        let run_json = runfile::run_json_for_export_dir(&dir);
        let warning = run_json
            .as_ref()
            .and_then(|j| RunFile::load(j).ok())
            .and_then(|rf| rf.uploads.last().cloned())
            .map(|u| {
                let at = chrono::DateTime::parse_from_rfc3339(&u.at)
                    .map(|d| d.format("%d.%m.%Y %H:%M").to_string())
                    .unwrap_or(u.at.clone());
                format!("Dieser Durchlauf wurde am {at} schon hochgeladen ({} Dokumente, Tag {}).", u.documents, u.tag)
            })
            .unwrap_or_default();
        let tag = run_json
            .as_ref()
            .and_then(|j| RunFile::load(j).ok())
            .and_then(|rf| rf.run_id)
            .map(|id| format!("{}{}", paperless::UPLOAD_TAG_PREFIX, id));
        let json = Value::Array(rows.iter().map(UploadRow::json).collect()).to_string();
        {
            let st = self.as_mut().st();
            st.upload_rows = rows;
            st.upload_run_json = run_json;
            st.upload_tag = tag;
            st.upload_generation += 1;
        }
        self.as_mut().set_upload_dir(qs(dir.to_string_lossy()));
        self.as_mut().set_upload_warning(qs(warning));
        self.as_mut().update_upload_summary();
        self.as_mut().upload_items_reset(qs(json));
    }

    pub fn start_upload(mut self: Pin<&mut Self>, only_failed: bool) {
        if self.rust().uploading {
            return;
        }
        let url = self.rust().st.settings.paperless_url.clone();
        let token = self.rust().st.token.clone().unwrap_or_default();
        let (items, tag, run_json) = {
            let st = self.as_mut().st();
            if st.upload_tag.is_none() || !only_failed && st.upload_rows.iter().all(|r| r.state == "ready" || r.state == "invalid") {
                // a fresh upload of a folder that is not a run gets its own id
                if st.upload_run_json.is_none() || st.upload_tag.is_none() {
                    st.upload_tag = Some(format!("{}{}", paperless::UPLOAD_TAG_PREFIX, new_upload_id()));
                }
            }
            let items: Vec<(usize, UploadRow)> = st
                .upload_rows
                .iter()
                .enumerate()
                .filter(|(_, r)| if only_failed { r.state == "failed" } else { r.state == "ready" })
                .map(|(i, r)| (i, r.clone()))
                .collect();
            (items, st.upload_tag.clone().unwrap_or_default(), st.upload_run_json.clone())
        };
        if items.is_empty() {
            self.as_mut().toast("info", "Keine Dateien zum Hochladen.");
            return;
        }
        let generation = self.rust().st.upload_generation;
        self.as_mut().set_uploading(true);
        self.as_mut().set_progress(0.0);
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let set = |idx: usize, state: &str, detail: String, task: Option<String>| {
                let state = state.to_string();
                let _ = qt.queue(move |mut b| {
                    if b.rust().st.upload_generation != generation {
                        return;
                    }
                    let json = {
                        let st = b.as_mut().st();
                        let Some(r) = st.upload_rows.get_mut(idx) else { return };
                        r.state = state;
                        r.detail = detail;
                        if task.is_some() {
                            r.task = task;
                        }
                        r.json().to_string()
                    };
                    b.as_mut().upload_item_changed(idx as i32, qs(json));
                    b.as_mut().update_upload_summary();
                });
            };
            let finish = |text: String, kind: &'static str| {
                let _ = qt.queue(move |mut b| {
                    b.as_mut().set_uploading(false);
                    b.as_mut().set_progress(-1.0);
                    b.as_mut().toast(kind, &text);
                    b.as_mut().update_upload_summary();
                });
            };
            let client = match paperless::Client::new(&url, &token) {
                Ok(c) => c,
                Err(e) => return finish(format!("Upload nicht möglich: {e:#}"), "error"),
            };
            let mut tags: HashMap<String, i64> = match client.tags() {
                Ok(t) => t.into_iter().map(|t| (t.name.to_lowercase(), t.id)).collect(),
                Err(e) => return finish(format!("Upload nicht möglich: {e:#}"), "error"),
            };
            let ensure = |name: &str, tags: &mut HashMap<String, i64>| -> anyhow::Result<i64> {
                if let Some(id) = tags.get(&name.to_lowercase()) {
                    return Ok(*id);
                }
                let t = client.create_tag(name)?;
                tags.insert(name.to_lowercase(), t.id);
                Ok(t.id)
            };
            let upload_tag_id = match ensure(&tag, &mut tags) {
                Ok(id) => id,
                Err(e) => return finish(format!("Upload-Tag lässt sich nicht anlegen: {e:#}"), "error"),
            };
            let total = items.len();
            let mut pending: Vec<(usize, String)> = Vec::new();
            for (n, (idx, row)) in items.iter().enumerate() {
                set(*idx, "sending", "wird übertragen".into(), None);
                let mut ids = vec![upload_tag_id];
                let mut err = None;
                for k in &row.keywords {
                    match ensure(k, &mut tags) {
                        Ok(id) => ids.push(id),
                        Err(e) => err = Some(format!("{e:#}")),
                    }
                }
                let result = match err {
                    Some(e) => Err(anyhow::anyhow!(e)),
                    None => client.upload(&row.path, &row.title, row.date.unwrap_or_default(), &ids),
                };
                match result {
                    Ok(task) => {
                        set(*idx, "processing", "Paperless verarbeitet …".into(), Some(task.clone()));
                        pending.push((*idx, task));
                    }
                    Err(e) => set(*idx, "failed", format!("{e:#}"), None),
                }
                let p = (n + 1) as f64 / total as f64 * 0.5;
                let _ = qt.queue(move |mut b| b.as_mut().set_progress(p));
            }
            // wait for Paperless to consume the documents
            let started = Instant::now();
            let sent = pending.len();
            let mut done_count = 0usize;
            while !pending.is_empty() && started.elapsed() < Duration::from_secs(3600) {
                std::thread::sleep(Duration::from_millis(1500));
                let mut still = Vec::new();
                for (idx, task) in pending {
                    match client.task_state(&task) {
                        Ok(TaskState::Pending) | Err(_) => still.push((idx, task)),
                        Ok(TaskState::Success { .. }) => {
                            done_count += 1;
                            set(idx, "done", "in Paperless".into(), None)
                        }
                        Ok(TaskState::Duplicate { message }) => set(idx, "duplicate", short_msg(&message), None),
                        Ok(TaskState::Failed { message }) => set(idx, "failed", short_msg(&message), None),
                    }
                }
                pending = still;
                let p = 0.5 + (sent - pending.len()) as f64 / sent.max(1) as f64 * 0.5;
                let _ = qt.queue(move |mut b| b.as_mut().set_progress(p));
            }
            for (idx, _) in &pending {
                set(*idx, "processing", "Paperless verarbeitet noch (später prüfen)".into(), None);
            }
            if let (Some(j), true) = (&run_json, done_count > 0) {
                let _ = runfile::record_upload(
                    j,
                    UploadRecord {
                        upload_id: tag.trim_start_matches(paperless::UPLOAD_TAG_PREFIX).to_string(),
                        tag: tag.clone(),
                        at: chrono::Local::now().to_rfc3339(),
                        documents: done_count,
                    },
                );
            }
            finish(format!("Upload beendet: {done_count} Dokumente in Paperless (Tag {tag})."), "info");
        });
    }

    pub fn list_upload_tags(self: Pin<&mut Self>) {
        let url = self.rust().st.settings.paperless_url.clone();
        let token = self.rust().st.token.clone().unwrap_or_default();
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let r = paperless::Client::new(&url, &token).and_then(|c| {
                let tags = c.upload_tags()?;
                let mut out = Vec::new();
                for t in tags.into_iter().take(50) {
                    let n = c.documents_with_tag(t.id).map(|d| d.len()).unwrap_or(0);
                    out.push(json!({"id": t.id, "name": t.name, "count": n}));
                }
                Ok(out)
            });
            let _ = qt.queue(move |mut b| match r {
                Ok(list) => b.as_mut().upload_tags_ready(qs(Value::Array(list).to_string())),
                Err(e) => {
                    b.as_mut().upload_tags_ready(qs("[]"));
                    b.as_mut().toast("error", &format!("Uploads lassen sich nicht lesen: {e:#}"));
                }
            });
        });
    }

    pub fn revert_upload(mut self: Pin<&mut Self>, tag_id: i32, tag_name: QString) {
        let url = self.rust().st.settings.paperless_url.clone();
        let token = self.rust().st.token.clone().unwrap_or_default();
        let name = tag_name.to_string();
        // Deleting the upload tag while Paperless still consumes documents of
        // this upload makes those fail with "Tag matching query does not exist".
        if let Some(msg) = revert_blocked(self.rust().uploading, self.rust().st.upload_tag.as_deref(), &self.rust().st.upload_rows, &name) {
            self.as_mut().toast("error", &msg);
            return;
        }
        self.as_mut().set_busy(true);
        self.as_mut().set_busy_text(qs("Upload wird zurückgenommen …"));
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let r = paperless::Client::new(&url, &token).and_then(|c| {
                let ids = c.documents_with_tag(tag_id as i64)?;
                c.delete_documents(&ids)?;
                c.delete_tag(tag_id as i64)?;
                Ok(ids.len())
            });
            let _ = qt.queue(move |mut b| {
                b.as_mut().set_busy(false);
                match r {
                    Ok(n) => b.as_mut().toast("info", &format!("{n} Dokumente aus Paperless gelöscht ({name}).")),
                    Err(e) => b.as_mut().toast("error", &format!("Zurücknehmen fehlgeschlagen: {e:#}")),
                }
            });
        });
    }

    // ------------------------------------------------------------- misc

    pub fn check_updates(self: Pin<&mut Self>) {
        let url = self.rust().st.settings.update_url.clone();
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let r = update::check(&url, sortex_core::VERSION);
            let _ = qt.queue(move |mut b| {
                let v = match r {
                    Ok(i) => {
                        let asset = if i.newer { i.asset.clone() } else { None };
                        // why the update cannot be installed from here, if it is newer
                        let blocker = match (&asset, i.newer) {
                            (_, false) => None,
                            (None, true) => Some("Das Release enthält kein Debian-Paket für diesen Rechner.".to_string()),
                            (Some(_), true) => update::install_blocker(),
                        };
                        let installable = asset.is_some() && blocker.is_none();
                        b.as_mut().st().update_asset = if installable { asset } else { None };
                        json!({"ok": true, "newer": i.newer, "latest": i.latest, "url": i.url,
                               "installable": installable, "hint": blocker.unwrap_or_default()})
                    }
                    Err(e) => json!({"ok": false, "error": format!("{e:#}")}),
                };
                b.as_mut().update_result(qs(v.to_string()));
            });
        });
    }

    /// Download the package found by `check_updates` and install it with
    /// pkexec + apt-get. Reports through `update_result` with a "phase":
    /// download (with progress), install, done or error.
    pub fn install_update(mut self: Pin<&mut Self>) {
        let st = self.as_mut().st();
        if st.update_installing {
            return;
        }
        let Some(asset) = st.update_asset.clone() else {
            self.as_mut().update_result(qs(json!({"phase": "error", "error": "Bitte zuerst nach Updates suchen."}).to_string()));
            return;
        };
        st.update_installing = true;
        log::info(format!("Update: lade {}", asset.url));
        let qt = self.qt_thread();
        self.as_mut().update_result(qs(json!({"phase": "download", "progress": 0.0}).to_string()));
        std::thread::spawn(move || {
            let mut last = std::time::Instant::now();
            let r = update::download(&asset, sortex_core::VERSION, |p| {
                if last.elapsed() >= std::time::Duration::from_millis(150) {
                    last = std::time::Instant::now();
                    let _ = qt.queue(move |mut b| {
                        b.as_mut().update_result(qs(json!({"phase": "download", "progress": p}).to_string()))
                    });
                }
            })
            .and_then(|deb| {
                let _ = qt.queue(|mut b| b.as_mut().update_result(qs(json!({"phase": "install"}).to_string())));
                let r = update::install(&deb);
                if let Some(dir) = deb.parent() {
                    let _ = std::fs::remove_dir_all(dir);
                }
                r
            });
            let _ = qt.queue(move |mut b| {
                b.as_mut().st().update_installing = false;
                let v = match r {
                    Ok(()) => {
                        b.as_mut().st().update_asset = None;
                        b.as_mut().toast("info", &format!("Update {} installiert. Nach einem Neustart ist es aktiv.", asset.name));
                        json!({"phase": "done"})
                    }
                    Err(e) => {
                        let text = format!("{e:#}");
                        b.as_mut().toast("error", &text);
                        json!({"phase": "error", "error": text})
                    }
                };
                b.as_mut().update_result(qs(v.to_string()));
            });
        });
    }

    /// Start a new instance of the (updated) program; the caller closes this one.
    pub fn relaunch(&self) {
        let exe = update::running_exe();
        if let Err(e) = std::process::Command::new(&exe).spawn() {
            log::error(format!("Neustart fehlgeschlagen ({}): {e}", exe.display()));
        }
    }

    pub fn autosave(mut self: Pin<&mut Self>) {
        let st = self.as_mut().st();
        if !st.autosave_pending || st.project.is_empty() {
            return;
        }
        st.autosave_pending = false;
        let path = settings::autosave_file();
        let rf = RunFile::from_project(&st.project, Path::new("/"), None);
        let _ = rf.save(&path);
    }

    pub fn autosave_info(&self) -> QString {
        let path = settings::autosave_file();
        let Ok(rf) = RunFile::load(&path) else { return qs("{}") };
        let saved = chrono::DateTime::parse_from_rfc3339(&rf.saved)
            .map(|d| d.format("%d.%m.%Y %H:%M").to_string())
            .unwrap_or(rf.saved.clone());
        let names: Vec<String> = rf
            .sources
            .iter()
            .map(|s| Path::new(&s.file).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
            .collect();
        qs(json!({"exists": true, "saved": saved, "pages": rf.pages.len(), "sources": names.join(", ")}).to_string())
    }

    pub fn restore_autosave(mut self: Pin<&mut Self>) -> QString {
        let path = settings::autosave_file();
        let project = match RunFile::load(&path).and_then(|rf| rf.to_project(&path)) {
            Ok(p) => p,
            Err(e) => return qs(format!("{e:#}")),
        };
        self.as_mut().install_project(project, false, None);
        self.as_mut().set_dirty(true);
        self.as_mut().st().autosave_pending = true;
        QString::default()
    }

    pub fn discard_autosave(self: Pin<&mut Self>) {
        let _ = std::fs::remove_file(settings::autosave_file());
    }

    pub fn url_to_path(&self, url: QString) -> QString {
        qs(url_to_path(&url.to_string()).to_string_lossy())
    }

    pub fn path_to_url(&self, path: QString) -> QString {
        qs(path_to_url(Path::new(&path.to_string())))
    }
}

/// Why a revert of upload `name` must wait, if it must.
fn revert_blocked(uploading: bool, current_tag: Option<&str>, rows: &[UploadRow], name: &str) -> Option<String> {
    if current_tag != Some(name) {
        return None;
    }
    if uploading || rows.iter().any(|r| r.state == "sending" || r.state == "processing") {
        return Some(
            "Dieser Upload wird noch von Paperless verarbeitet. Bitte warten, bis alle Dokumente fertig sind, dann zurücknehmen."
                .into(),
        );
    }
    None
}

fn short_msg(m: &str) -> String {
    let m = m.trim();
    let lower = m.to_lowercase();
    if lower.contains("duplicate") {
        return "schon in Paperless vorhanden (Duplikat)".into();
    }
    if lower.contains("tag matching query does not exist") {
        return "ein Tag wurde in Paperless gelöscht, während das Dokument verarbeitet wurde – bitte erneut hochladen".into();
    }
    m.chars().take(160).collect()
}

/// Read the token once at start; an error means the keyring is unusable.
fn keyring_probe() -> anyhow::Result<Option<String>> {
    settings::load_token()
}
