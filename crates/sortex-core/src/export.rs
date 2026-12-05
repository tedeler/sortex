//! Writing the single PDFs of a run.
//!
//! Pages are copied object by object from the stack PDFs (no re-rendering,
//! the scan quality stays untouched). The user rotation is added to the page's
//! `/Rotate`, and a small stamp with the original page number and the scan
//! date is drawn at the visual bottom of every page.

use crate::dates;
use crate::filename;
use crate::model::Project;
use anyhow::{Context, Result, bail};
use chrono::NaiveDate;
use lopdf::{Dictionary, Document, Object, ObjectId, Stream, StringFormat};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ExportedDoc {
    pub file_name: String,
    pub first_row: usize,
    pub page_count: usize,
}

/// One document as it will be written: the planned file name and the pages.
#[derive(Debug, Clone, PartialEq)]
pub struct PlannedDoc {
    pub file_name: String,
    pub first_row: usize,
    pub rows: Vec<usize>,
    pub date: Option<NaiveDate>,
    pub keywords: Vec<String>,
    /// Stamp numbers (position in the paper stack) of the pages.
    pub numbers: Vec<usize>,
}

/// Plan the export: file names (with `_v2` … for equal names) and pages of
/// every document. `taken(name)` tells whether a lower-case file name is
/// already used in the target directory. Documents without a date get an
/// empty file name.
pub fn plan(project: &Project, mut taken: impl FnMut(&str) -> bool) -> Vec<PlannedDoc> {
    let mut used: HashSet<String> = HashSet::new();
    project
        .documents()
        .into_iter()
        .map(|d| {
            let file_name = match d.date {
                Some(date) => {
                    let name = filename::build_unique_name(date, &d.keywords, |n| used.contains(n) || taken(n));
                    used.insert(name.to_lowercase());
                    name
                }
                None => String::new(),
            };
            PlannedDoc {
                file_name,
                first_row: d.first_row,
                numbers: d.rows.iter().map(|&r| project.original_number(r)).collect(),
                rows: d.rows,
                date: d.date,
                keywords: d.keywords,
            }
        })
        .collect()
}

/// Write the document list as CSV (semicolon separated, UTF-8 with BOM so
/// that spreadsheet programs open it correctly).
pub fn report_csv(docs: &[PlannedDoc]) -> String {
    fn cell(s: &str) -> String {
        if s.contains([';', '"', '\n']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.to_string() }
    }
    let mut out = String::from("\u{feff}Datei;Datum;Keywords;Seiten;Seitennummern\n");
    for d in docs {
        let nums: Vec<String> = d.numbers.iter().map(|n| n.to_string()).collect();
        out.push_str(&format!(
            "{};{};{};{};{}\n",
            cell(&d.file_name),
            d.date.map(dates::display).unwrap_or_default(),
            cell(&d.keywords.join(", ")),
            d.rows.len(),
            cell(&nums.join(", ")),
        ));
    }
    out
}

/// Export all documents of the project into `export_dir`.
/// `progress(done, total)` is called after each document.
pub fn export_documents(
    project: &Project,
    export_dir: &Path,
    mut progress: impl FnMut(usize, usize),
) -> Result<Vec<ExportedDoc>> {
    if !project.can_export() {
        bail!("Die Eingabe ist noch nicht vollständig definiert.");
    }
    std::fs::create_dir_all(export_dir)?;
    let sources = load_sources(project)?;
    let page_ids: Vec<Vec<ObjectId>> =
        sources.iter().map(|d| d.get_pages().values().copied().collect()).collect();

    let taken: HashSet<String> = std::fs::read_dir(export_dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_lowercase())
        .collect();
    let docs = plan(project, |n| taken.contains(n));
    let total = docs.len();
    let mut out = Vec::new();
    for (i, d) in docs.iter().enumerate() {
        let path = export_dir.join(&d.file_name);
        write_document(project, &d.rows, &sources, &page_ids, &path, &d.file_name)?;
        out.push(ExportedDoc { file_name: d.file_name.clone(), first_row: d.first_row, page_count: d.rows.len() });
        progress(i + 1, total);
    }
    Ok(out)
}

/// Write all deleted pages (with their stamp) into one PDF, so that nothing
/// is lost unseen. Returns the number of pages, 0 if there are none (then no
/// file is written).
pub fn export_deleted(project: &Project, path: &Path) -> Result<usize> {
    let rows: Vec<usize> =
        (0..project.pages.len()).filter(|&r| project.pages[r].category == crate::model::Category::Delete).collect();
    if rows.is_empty() {
        return Ok(0);
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let sources = load_sources(project)?;
    let page_ids: Vec<Vec<ObjectId>> =
        sources.iter().map(|d| d.get_pages().values().copied().collect()).collect();
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    write_document(project, &rows, &sources, &page_ids, path, &name)?;
    Ok(rows.len())
}

/// Number of pages of a PDF file.
pub fn page_count(path: &Path) -> Result<usize> {
    let doc = Document::load(path).with_context(|| format!("{} lässt sich nicht lesen", path.display()))?;
    Ok(doc.get_pages().len())
}

fn load_sources(project: &Project) -> Result<Vec<Document>> {
    let mut sources: Vec<Document> = Vec::new();
    for s in &project.sources {
        let doc = Document::load(&s.path).with_context(|| format!("{} lässt sich nicht lesen", s.path.display()))?;
        sources.push(doc);
    }
    Ok(sources)
}

fn write_document(
    project: &Project,
    rows: &[usize],
    sources: &[Document],
    page_ids: &[Vec<ObjectId>],
    path: &Path,
    name: &str,
) -> Result<()> {
    let mut dst = Document::with_version("1.7");
    let pages_id = dst.new_object_id();
    let font_id = dst.add_object(Dictionary::from_iter(vec![
        ("Type", Object::Name(b"Font".to_vec())),
        ("Subtype", Object::Name(b"Type1".to_vec())),
        ("BaseFont", Object::Name(b"Helvetica".to_vec())),
        ("Encoding", Object::Name(b"WinAnsiEncoding".to_vec())),
    ]));
    let mut maps: HashMap<usize, HashMap<ObjectId, ObjectId>> = HashMap::new();
    let mut kids = Vec::new();
    for &row in rows {
        let page = &project.pages[row];
        let src = &sources[page.source];
        let src_page_id = *page_ids[page.source]
            .get(page.page as usize)
            .with_context(|| format!("Seite {} fehlt in der Quelle", page.page + 1))?;
        let map = maps.entry(page.source).or_default();
        let new_page = dst.new_object_id();
        map.insert(src_page_id, new_page);

        let src_dict = src.get_dictionary(src_page_id)?;
        let mut dict = Dictionary::new();
        for (k, v) in src_dict.iter() {
            if k == b"Parent" {
                continue;
            }
            dict.set(k.clone(), copy_obj(src, &mut dst, v, map));
        }
        for key in [&b"Resources"[..], b"MediaBox", b"CropBox", b"Rotate"] {
            if !dict.has(key) {
                if let Some(v) = inherited(src, src_page_id, key) {
                    let c = copy_obj(src, &mut dst, &v, map);
                    dict.set(key.to_vec(), c);
                }
            }
        }
        dict.set("Parent", Object::Reference(pages_id));
        let base_rot = dict.get(b"Rotate").ok().and_then(|o| o.as_i64().ok()).unwrap_or(0);
        let rotation = ((base_rot + page.rotation as i64).rem_euclid(360)) as i32;
        dict.set("Rotate", Object::Integer(rotation as i64));

        // --- stamp
        let bbox = page_box(&dst, &dict);
        let scan = project.sources[page.source].scan_date;
        let text = stamp_text(project.original_number(row), scan);
        add_stamp(&mut dst, &mut dict, font_id, &text, bbox, rotation)?;

        dst.objects.insert(new_page, Object::Dictionary(dict));
        kids.push(Object::Reference(new_page));
    }
    let count = kids.len() as i64;
    dst.objects.insert(
        pages_id,
        Object::Dictionary(Dictionary::from_iter(vec![
            ("Type", Object::Name(b"Pages".to_vec())),
            ("Kids", Object::Array(kids)),
            ("Count", Object::Integer(count)),
        ])),
    );
    let catalog = dst.add_object(Dictionary::from_iter(vec![
        ("Type", Object::Name(b"Catalog".to_vec())),
        ("Pages", Object::Reference(pages_id)),
    ]));
    let title = name.trim_end_matches(".pdf");
    let now = chrono::Local::now().format("D:%Y%m%d%H%M%S").to_string();
    let info = dst.add_object(Dictionary::from_iter(vec![
        ("Title", Object::String(title.as_bytes().to_vec(), StringFormat::Literal)),
        ("Producer", Object::String(format!("Sortex {}", crate::VERSION).into_bytes(), StringFormat::Literal)),
        ("CreationDate", Object::String(now.into_bytes(), StringFormat::Literal)),
    ]));
    dst.trailer.set("Root", Object::Reference(catalog));
    dst.trailer.set("Info", Object::Reference(info));
    let tmp = path.with_extension("pdf.tmp");
    dst.save(&tmp).with_context(|| format!("{} lässt sich nicht schreiben", tmp.display()))?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

fn is_page_node(obj: &Object) -> bool {
    match obj {
        Object::Dictionary(d) => d.has_type(b"Page") || d.has_type(b"Pages"),
        _ => false,
    }
}

/// Deep copy of an object from `src` into `dst`. References to other pages
/// (links, destinations) are dropped so the rest of the stack is not pulled in.
fn copy_obj(src: &Document, dst: &mut Document, obj: &Object, map: &mut HashMap<ObjectId, ObjectId>) -> Object {
    match obj {
        Object::Reference(id) => {
            if let Some(new) = map.get(id) {
                return Object::Reference(*new);
            }
            let Ok(target) = src.get_object(*id) else { return Object::Null };
            if is_page_node(target) {
                return Object::Null;
            }
            let new = dst.new_object_id();
            map.insert(*id, new);
            let copied = copy_obj(src, dst, target, map);
            dst.objects.insert(new, copied);
            Object::Reference(new)
        }
        Object::Array(a) => Object::Array(a.iter().map(|o| copy_obj(src, dst, o, map)).collect()),
        Object::Dictionary(d) => {
            let mut nd = Dictionary::new();
            for (k, v) in d.iter() {
                nd.set(k.clone(), copy_obj(src, dst, v, map));
            }
            Object::Dictionary(nd)
        }
        Object::Stream(s) => {
            let mut nd = Dictionary::new();
            for (k, v) in s.dict.iter() {
                nd.set(k.clone(), copy_obj(src, dst, v, map));
            }
            let mut ns = Stream::new(nd, s.content.clone());
            ns.allows_compression = s.allows_compression;
            ns.start_position = None;
            Object::Stream(ns)
        }
        other => other.clone(),
    }
}

fn inherited(doc: &Document, page: ObjectId, key: &[u8]) -> Option<Object> {
    let mut current = doc.get_dictionary(page).ok()?;
    for _ in 0..64 {
        if let Ok(v) = current.get(key) {
            return Some(v.clone());
        }
        let parent = current.get(b"Parent").ok()?.as_reference().ok()?;
        current = doc.get_dictionary(parent).ok()?;
    }
    None
}

fn deref<'a>(doc: &'a Document, obj: &'a Object) -> &'a Object {
    match obj {
        Object::Reference(id) => doc.get_object(*id).unwrap_or(obj),
        _ => obj,
    }
}

fn num(o: &Object) -> f64 {
    match o {
        Object::Integer(i) => *i as f64,
        Object::Real(r) => *r,
        _ => 0.0,
    }
}

/// Visible box of the page in default user space: [x0, y0, x1, y1].
fn page_box(doc: &Document, page: &Dictionary) -> [f64; 4] {
    let get = |key: &[u8]| -> Option<[f64; 4]> {
        let arr = deref(doc, page.get(key).ok()?).as_array().ok()?;
        if arr.len() != 4 {
            return None;
        }
        let v: Vec<f64> = arr.iter().map(|o| num(deref(doc, o))).collect();
        Some([v[0].min(v[2]), v[1].min(v[3]), v[0].max(v[2]), v[1].max(v[3])])
    };
    get(b"CropBox").or_else(|| get(b"MediaBox")).unwrap_or([0.0, 0.0, 595.0, 842.0])
}

pub fn stamp_text(number: usize, scan_date: Option<NaiveDate>) -> String {
    match scan_date {
        Some(d) => format!("Scan {} \u{b7} Seite {}", dates::display(d), number),
        None => format!("Seite {number}"),
    }
}

fn to_winansi(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| match c {
            '\u{b7}' => 0xB7,
            c if (c as u32) < 0x80 => c as u8,
            'ä' => 0xE4, 'ö' => 0xF6, 'ü' => 0xFC, 'Ä' => 0xC4, 'Ö' => 0xD6, 'Ü' => 0xDC, 'ß' => 0xDF,
            _ => b'?',
        })
        .collect()
}

/// Width of a Helvetica string in units of 1/1000 em.
fn helvetica_width(s: &str) -> f64 {
    s.chars()
        .map(|c| match c {
            '0'..='9' => 556.0,
            ' ' | '.' | ',' | ':' | '\u{b7}' => 278.0,
            'i' | 'l' | 'j' => 222.0,
            'f' | 't' => 278.0,
            'r' => 333.0,
            'm' | 'w' => 833.0,
            'A'..='Z' => 667.0,
            _ => 556.0,
        })
        .sum()
}

const STAMP_SIZE: f64 = 7.0;
const STAMP_MARGIN: f64 = 6.0;

fn add_stamp(
    dst: &mut Document,
    page: &mut Dictionary,
    font_id: ObjectId,
    text: &str,
    bbox: [f64; 4],
    rotation: i32,
) -> Result<()> {
    let [x0, y0, x1, y1] = bbox;
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let w = helvetica_width(text) / 1000.0 * STAMP_SIZE;
    let h = STAMP_SIZE;
    // Text direction (a, b), "up" direction (c, d) and the centre of the
    // visual bottom edge, all in unrotated user space.
    let (a, b, c, d, ex, ey) = match rotation {
        90 => (0.0, 1.0, -1.0, 0.0, x1 - STAMP_MARGIN, cy),
        180 => (-1.0, 0.0, 0.0, -1.0, cx, y1 - STAMP_MARGIN),
        270 => (0.0, -1.0, 1.0, 0.0, x0 + STAMP_MARGIN, cy),
        _ => (1.0, 0.0, 0.0, 1.0, cx, y0 + STAMP_MARGIN),
    };
    let ox = ex - a * w / 2.0;
    let oy = ey - b * w / 2.0;
    let mut content = Vec::new();
    content.extend_from_slice(b"\nQ\nq\n");
    content.extend_from_slice(format!("{a} {b} {c} {d} {ox:.2} {oy:.2} cm\n").as_bytes());
    content.extend_from_slice(format!("1 1 1 rg -2 -1.8 {:.2} {:.2} re f\n", w + 4.0, h + 1.6).as_bytes());
    content.extend_from_slice(format!("0.3 g BT /SxStamp {STAMP_SIZE} Tf 0 0 Td (").as_bytes());
    for byte in to_winansi(text) {
        if matches!(byte, b'(' | b')' | b'\\') {
            content.push(b'\\');
        }
        content.push(byte);
    }
    content.extend_from_slice(b") Tj ET\nQ\n");

    let open = dst.add_object(Stream::new(Dictionary::new(), b"q\n".to_vec()));
    let close = dst.add_object(Stream::new(Dictionary::new(), content));
    let mut contents = vec![Object::Reference(open)];
    match page.get(b"Contents").ok().cloned() {
        Some(Object::Array(arr)) => contents.extend(arr),
        Some(o @ Object::Reference(_)) => {
            // a reference may point to an array of streams
            if let Object::Array(arr) = deref(dst, &o).clone() {
                contents.extend(arr);
            } else {
                contents.push(o);
            }
        }
        _ => {}
    }
    contents.push(Object::Reference(close));
    page.set("Contents", Object::Array(contents));

    // Resources: private copy for this page with the stamp font added.
    let mut res = match page.get(b"Resources").ok().map(|o| deref(dst, o).clone()) {
        Some(Object::Dictionary(d)) => d,
        _ => Dictionary::new(),
    };
    let mut fonts = match res.get(b"Font").ok().map(|o| deref(dst, o).clone()) {
        Some(Object::Dictionary(d)) => d,
        _ => Dictionary::new(),
    };
    fonts.set("SxStamp", Object::Reference(font_id));
    res.set("Font", Object::Dictionary(fonts));
    page.set("Resources", Object::Dictionary(res));
    Ok(())
}

/// Copy the stack PDFs into `dir`, returning the new paths in source order.
pub fn copy_sources(project: &Project, dir: &Path) -> Result<Vec<PathBuf>> {
    std::fs::create_dir_all(dir)?;
    let mut used: HashSet<String> = HashSet::new();
    let mut out = Vec::new();
    for s in &project.sources {
        let base = s.file_name();
        let (stem, ext) = base.rsplit_once('.').unwrap_or((&base, "pdf"));
        let mut name = base.clone();
        let mut n = 2;
        while !used.insert(name.to_lowercase()) {
            name = format!("{stem}_{n}.{ext}");
            n += 1;
        }
        let target = dir.join(&name);
        if s.path != target {
            std::fs::copy(&s.path, &target)
                .with_context(|| format!("{} lässt sich nicht kopieren", s.path.display()))?;
        }
        out.push(target);
    }
    Ok(out)
}
