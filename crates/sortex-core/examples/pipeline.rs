//! Developer check: analyse stack PDFs, fill in suggested data and extract.
//!     cargo run -p sortex-core --example pipeline -- <out-dir> <stack.pdf>...
use sortex_core::{analysis, dates, model::*, runfile};
use std::path::PathBuf;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = PathBuf::from(&args[0]);
    let mut sources = Vec::new();
    for a in &args[1..] {
        let p = PathBuf::from(a);
        let info = analysis::source_info(&p)?;
        println!("{}: {} Seiten, Scan-Datum {:?}", a, info.page_count, info.scan_date);
        sources.push(Source { path: p, page_count: info.page_count, scan_date: info.scan_date });
    }
    let mut project = Project::new(sources.clone());
    let mut texts = vec![];
    for row in 0..project.pages.len() {
        let pg = project.pages[row].clone();
        let doc = analysis::open(&project.sources[pg.source].path)?;
        let a = analysis::analyse_page(&doc, pg.page)?;
        let blank = a.is_blank(5);
        println!(
            "Zeile {:2}: Tinte {:.4} leer={} Drehung={:?} Daten={:?}",
            row + 1, a.ink_ratio, blank, a.suggested_rotation,
            dates::extract_dates(&a.text).iter().map(|d| dates::display(*d)).collect::<Vec<_>>()
        );
        project.apply_detection(row, blank, a.suggested_rotation);
        texts.push(a.text);
        let cache = analysis::cache_dir_for(&out.join("cache"), &project.sources[pg.source].path);
        analysis::render_png(&doc, pg.page, analysis::THUMB_SIZE, &analysis::thumb_path(&cache, pg.page))?;
    }
    // every non-blank page whose text has a letterhead starts a document
    for row in 0..project.pages.len() {
        let t = &texts[row];
        if project.pages[row].category != Category::Delete && !t.contains("Seite 2") && !t.trim().is_empty() {
            project.set_category(&[row], Category::First);
        }
    }
    let rows = project.rows_with_rotation_suggestion();
    project.accept_rotation(&rows);
    for doc in project.documents() {
        let d = dates::extract_dates(&texts[doc.first_row]).first().copied();
        let kw: Vec<String> = texts[doc.first_row].lines().next().unwrap_or("x").split_whitespace().take(2).map(String::from).collect();
        project.set_date(&[doc.first_row], d);
        project.set_keywords(&[doc.first_row], &kw);
    }
    for (i, s) in project.sources.clone().iter().enumerate() {
        if s.scan_date.is_none() {
            project.set_scan_date(i, dates::parse_user_date("05.12.2025"));
        }
    }
    println!("Probleme: {:?}", project.issues());
    let r = runfile::extract(&project, &out, |d, t| println!("  {d}/{t}"))?;
    for d in &r.documents {
        println!("{} ({} Seiten, ab Zeile {})", d.file_name, d.page_count, d.first_row + 1);
    }
    println!("{}", r.run_dir.display());
    let rf = runfile::RunFile::load(&r.json_path)?;
    let back = rf.to_project(&r.json_path)?;
    assert_eq!(back.pages, project.pages);
    println!("run.json ok");
    Ok(())
}
