//! Extract a small run and check report, deleted pages and "Export prüfen".
use chrono::NaiveDate;
use lopdf::{Dictionary, Document, Object, Stream};
use sortex_core::model::{Category, Project, Source};
use sortex_core::{export, runfile, settings::Settings};
use std::path::{Path, PathBuf};

fn make_pdf(path: &Path, pages: usize) {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let mut kids = vec![];
    for i in 0..pages {
        let content = doc.add_object(Stream::new(Dictionary::new(), format!("% page {i}").into_bytes()));
        let page = doc.add_object(Dictionary::from_iter(vec![
            ("Type", Object::Name(b"Page".to_vec())),
            ("Parent", Object::Reference(pages_id)),
            ("MediaBox", Object::Array(vec![0.into(), 0.into(), 595.into(), 842.into()])),
            ("Contents", Object::Reference(content)),
            ("Resources", Object::Dictionary(Dictionary::new())),
        ]));
        kids.push(Object::Reference(page));
    }
    doc.objects.insert(
        pages_id,
        Object::Dictionary(Dictionary::from_iter(vec![
            ("Type", Object::Name(b"Pages".to_vec())),
            ("Kids", Object::Array(kids)),
            ("Count", Object::Integer(pages as i64)),
        ])),
    );
    let catalog = doc.add_object(Dictionary::from_iter(vec![
        ("Type", Object::Name(b"Catalog".to_vec())),
        ("Pages", Object::Reference(pages_id)),
    ]));
    doc.trailer.set("Root", Object::Reference(catalog));
    doc.save(path).unwrap();
}

fn d(day: u32) -> Option<NaiveDate> {
    NaiveDate::from_ymd_opt(2025, 11, day)
}

fn setup(dir: &Path) -> Project {
    let src: PathBuf = dir.join("stapel.pdf");
    make_pdf(&src, 5);
    let mut p = Project::new(vec![Source { path: src, page_count: 5, scan_date: d(30) }]);
    p.set_category(&[2], Category::First);
    p.set_category(&[4], Category::Delete);
    p.set_date(&[0], d(3));
    p.set_keywords(&[0], &["Stadtwerke".into(), "Strom".into()]);
    p.set_date(&[2], d(3));
    p.set_keywords(&[2], &["Stadtwerke".into(), "Strom".into()]);
    p
}

#[test]
fn extract_writes_report_deleted_pages_and_verifies() {
    let tmp = tempfile::tempdir().unwrap();
    let mut p = setup(tmp.path());
    // page 4 (row 3) belongs to the first document
    assert_eq!(p.move_rows_to(&[3], 1), vec![1]);
    let plan = export::plan(&p, |_| false);
    assert_eq!(plan.len(), 2);
    assert_ne!(plan[0].file_name, plan[1].file_name, "equal names get a counter");
    assert_eq!(plan[0].numbers, vec![1, 4, 2]);
    assert_eq!(plan[1].numbers, vec![3]);

    let r = runfile::extract(&p, &tmp.path().join("out"), |_, _| {}).unwrap();
    assert_eq!(r.documents.len(), 2);
    assert_eq!(export::page_count(&r.export_dir.join(&plan[0].file_name)).unwrap(), 3);
    assert_eq!(export::page_count(&r.run_dir.join(runfile::DELETED_FILE)).unwrap(), 1);

    let csv = std::fs::read_to_string(r.run_dir.join(runfile::REPORT_FILE)).unwrap();
    assert!(csv.starts_with('\u{feff}'));
    assert!(csv.contains(&format!("{};03.11.2025;Stadtwerke, Strom;3;1, 4, 2", plan[0].file_name)), "{csv}");

    let json = runfile::find_run_json(&r.export_dir).unwrap();
    let v = runfile::verify(&json).unwrap();
    assert!(v.ok(), "{:?}", v.problems);
    assert_eq!((v.expected_documents, v.found_documents, v.expected_pages, v.found_pages), (2, 2, 4, 4));

    // reordered pages survive the round trip through run.json
    let back = runfile::RunFile::load(&json).unwrap().to_project(&json).unwrap();
    assert_eq!(back.pages, p.pages);

    std::fs::remove_file(r.export_dir.join(&plan[1].file_name)).unwrap();
    std::fs::write(r.export_dir.join("fremd.pdf"), b"x").unwrap();
    let v = runfile::verify(&json).unwrap();
    assert!(!v.ok());
    assert_eq!(v.problems.len(), 2, "{:?}", v.problems);
}

#[test]
fn no_deleted_file_without_deleted_pages() {
    let tmp = tempfile::tempdir().unwrap();
    let mut p = setup(tmp.path());
    p.set_category(&[4], Category::Follow);
    let r = runfile::extract(&p, &tmp.path().join("out"), |_, _| {}).unwrap();
    assert!(!r.run_dir.join(runfile::DELETED_FILE).exists());
    assert!(runfile::verify(&r.json_path).unwrap().ok());
}

#[test]
fn recent_files_are_unique_and_limited() {
    let mut s = Settings::default();
    for i in 0..12 {
        s.add_recent(Path::new(&format!("/tmp/{i}.json")));
    }
    s.add_recent(Path::new("/tmp/5.json"));
    assert_eq!(s.recent_files.len(), 8);
    assert_eq!(s.recent_files[0], "/tmp/5.json");
    assert_eq!(s.recent_files.iter().filter(|r| *r == "/tmp/5.json").count(), 1);
}

/// Text of all content streams of each page of a PDF.
fn page_texts(path: &Path) -> Vec<String> {
    let mut doc = Document::load(path).unwrap();
    doc.decompress();
    doc.get_pages().values().map(|&id| String::from_utf8_lossy(&doc.get_page_content(id)).into_owned()).collect()
}

#[test]
fn stamp_shows_the_original_page_number_after_moving() {
    let tmp = tempfile::tempdir().unwrap();
    let mut p = setup(tmp.path());
    // paper page 4 goes behind paper page 1
    assert_eq!(p.move_rows_to(&[3], 1), vec![1]);
    assert_eq!(p.moved_rows(), vec![false, true, false, false, false]);
    let r = runfile::extract(&p, &tmp.path().join("out"), |_, _| {}).unwrap();
    let plan = export::plan(&p, |_| false);
    let texts = page_texts(&r.export_dir.join(&plan[0].file_name));
    assert_eq!(texts.len(), 3);
    for (text, n) in texts.iter().zip([1, 4, 2]) {
        assert!(text.contains(&format!("Seite {n})")), "Seite {n} fehlt: {text}");
    }
    assert!(!texts[1].contains("Seite 2)"));
}
