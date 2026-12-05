//! Reading stack PDFs with MuPDF: page count, scan date, rendering, OCR text,
//! blank page and orientation detection.
//!
//! MuPDF documents are not `Send`; every worker thread opens its own
//! [`mupdf::Document`].

use crate::dates;
use anyhow::{Context, Result};
use chrono::NaiveDate;
use mupdf::{Colorspace, Document, Matrix, MetadataName, TextPageFlags};
use std::path::{Path, PathBuf};

/// Basic facts about a stack PDF.
#[derive(Debug, Clone)]
pub struct SourceInfo {
    pub page_count: u32,
    pub scan_date: Option<NaiveDate>,
}

pub fn source_info(path: &Path) -> Result<SourceInfo> {
    let doc = open(path)?;
    let page_count = doc.page_count()? as u32;
    let scan_date = doc
        .metadata(MetadataName::CreationDate)
        .ok()
        .and_then(|v| dates::parse_pdf_date(&v))
        .or_else(|| doc.metadata(MetadataName::ModDate).ok().and_then(|v| dates::parse_pdf_date(&v)));
    Ok(SourceInfo { page_count, scan_date })
}

pub fn open(path: &Path) -> Result<Document> {
    let p = path.to_str().context("Pfad ist kein gültiges UTF-8")?;
    let doc = Document::open(p).with_context(|| format!("{} lässt sich nicht öffnen", path.display()))?;
    Ok(doc)
}

/// Result of analysing one page.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PageAnalysis {
    /// OCR text of the page (from the scanner's text layer).
    pub text: String,
    /// Share of pixels that differ from the paper colour.
    pub ink_ratio: f32,
    /// Clockwise rotation that would make the text upright, if not 0.
    pub suggested_rotation: Option<u16>,
}

/// Thresholds for the blank page sensitivity setting 1 (strict) … 10 (generous).
pub fn blank_threshold(sensitivity: u8) -> f32 {
    const T: [f32; 10] = [0.0002, 0.0004, 0.0007, 0.001, 0.0015, 0.002, 0.003, 0.005, 0.008, 0.012];
    T[(sensitivity.clamp(1, 10) - 1) as usize]
}

impl PageAnalysis {
    pub fn is_blank(&self, sensitivity: u8) -> bool {
        let letters = self.text.chars().filter(|c| c.is_alphanumeric()).count();
        self.ink_ratio < blank_threshold(sensitivity) && letters < 8
    }
}

pub fn analyse_page(doc: &Document, page_index: u32) -> Result<PageAnalysis> {
    let page = doc.load_page(page_index as i32)?;
    // --- text and orientation
    let tp = page.to_text_page(TextPageFlags::empty())?;
    let mut text = String::new();
    let mut votes = [0usize; 4]; // 0°, 90°, 180°, 270° text direction
    for block in tp.blocks() {
        for line in block.lines() {
            let chars: Vec<_> = line.chars().collect();
            for ch in &chars {
                if let Some(c) = ch.char() {
                    text.push(c);
                }
            }
            text.push('\n');
            let letters = chars.iter().filter(|c| c.char().is_some_and(|c| c.is_alphanumeric())).count();
            if letters < 2 {
                continue;
            }
            let q = chars[0].quad();
            let (dx, dy) = if chars.len() >= 2 {
                let a = chars[0].origin();
                let b = chars[chars.len() - 1].origin();
                (b.x - a.x, b.y - a.y)
            } else {
                (q.ur.x - q.ul.x, q.ur.y - q.ul.y)
            };
            let bin = if dx.abs() >= dy.abs() {
                if dx >= 0.0 { 0 } else { 2 }
            } else if dy > 0.0 {
                1 // text runs downwards: content turned 90° clockwise
            } else {
                3
            };
            votes[bin] += letters;
        }
    }
    let total: usize = votes.iter().sum();
    let (best, best_votes) = votes.iter().enumerate().max_by_key(|(_, v)| **v).unwrap();
    let suggested_rotation = if total >= 20 && best != 0 && *best_votes * 10 >= total * 7 {
        // rotate back: content turned by 90 needs 270, by 180 needs 180, by 270 needs 90
        Some(match best {
            1 => 270,
            2 => 180,
            _ => 90,
        })
    } else {
        None
    };

    // --- ink ratio at ~50 dpi
    let scale = 50.0 / 72.0;
    let pix = page.to_pixmap(&Matrix::new_scale(scale, scale), &Colorspace::device_rgb(), false, false)?;
    let ink_ratio = ink_ratio(pix.samples(), pix.width() as usize, pix.height() as usize, pix.n() as usize, pix.stride() as usize);

    Ok(PageAnalysis { text, ink_ratio, suggested_rotation })
}

/// Share of pixels that differ clearly from the paper colour (the per-channel
/// median), ignoring a 4 % margin where scanners leave dark edges.
pub fn ink_ratio(samples: &[u8], w: usize, h: usize, n: usize, stride: usize) -> f32 {
    if w == 0 || h == 0 || n < 3 {
        return 0.0;
    }
    let mx = (w as f32 * 0.04) as usize;
    let my = (h as f32 * 0.04) as usize;
    let mut hist = [[0u32; 256]; 3];
    let mut count = 0u32;
    for y in my..h.saturating_sub(my) {
        let row = &samples[y * stride..];
        for x in mx..w.saturating_sub(mx) {
            for c in 0..3 {
                hist[c][row[x * n + c] as usize] += 1;
            }
            count += 1;
        }
    }
    if count == 0 {
        return 0.0;
    }
    let mut bg = [0u8; 3];
    for c in 0..3 {
        let mut acc = 0;
        for (v, &k) in hist[c].iter().enumerate() {
            acc += k;
            if acc * 2 >= count {
                bg[c] = v as u8;
                break;
            }
        }
    }
    let mut ink = 0u32;
    for y in my..h.saturating_sub(my) {
        let row = &samples[y * stride..];
        for x in mx..w.saturating_sub(mx) {
            let p = &row[x * n..x * n + 3];
            let diff = (0..3).map(|c| (p[c] as i32 - bg[c] as i32).abs()).max().unwrap_or(0);
            if diff > 60 {
                ink += 1;
            }
        }
    }
    ink as f32 / count as f32
}

/// Render a page to PNG so that its longer side has `long_side` pixels.
pub fn render_png(doc: &Document, page_index: u32, long_side: f32, out: &Path) -> Result<()> {
    let page = doc.load_page(page_index as i32)?;
    let b = page.bounds()?;
    let longest = (b.x1 - b.x0).max(b.y1 - b.y0).max(1.0);
    let scale = long_side / longest;
    let pix = page.to_pixmap(&Matrix::new_scale(scale, scale), &Colorspace::device_rgb(), false, false)?;
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = out.with_extension("tmp");
    let f = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
    write_png_fast(f, pix.width(), pix.height(), pix.n() as usize, pix.stride() as usize, pix.samples())?;
    std::fs::rename(&tmp, out)?;
    Ok(())
}

/// Writes RGB samples as PNG with fast compression: about 20x faster than
/// MuPDF's own PNG writer (default zlib level) for a few percent more bytes
/// per page – the encoder used to take as long as the rendering itself.
fn write_png_fast(w: impl std::io::Write, width: u32, height: u32, n: usize, stride: usize, samples: &[u8]) -> Result<()> {
    anyhow::ensure!(n == 3, "unerwartetes Pixelformat ({n} Kanäle)");
    let mut enc = png::Encoder::new(w, width, height);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_compression(png::Compression::Fast);
    let mut writer = enc.write_header()?;
    let row = width as usize * 3;
    if stride == row {
        writer.write_image_data(&samples[..row * height as usize])?;
    } else {
        let mut data = Vec::with_capacity(row * height as usize);
        for y in 0..height as usize {
            data.extend_from_slice(&samples[y * stride..y * stride + row]);
        }
        writer.write_image_data(&data)?;
    }
    writer.finish()?;
    Ok(())
}

/// Cache directory for rendered images of one source file.
pub fn cache_dir_for(cache_root: &Path, source: &Path) -> PathBuf {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    source.hash(&mut h);
    if let Ok(meta) = std::fs::metadata(source) {
        meta.len().hash(&mut h);
        if let Ok(m) = meta.modified() {
            m.hash(&mut h);
        }
    }
    cache_root.join(format!("{:016x}", h.finish()))
}

pub fn analysis_path(cache: &Path, page_index: u32) -> PathBuf {
    cache.join(format!("p{page_index:04}_a.json"))
}

/// Analyse a page and render its thumbnail, reusing earlier results from the
/// cache directory. Returns the analysis and the thumbnail path.
pub fn analyse_cached(doc: &Document, cache: &Path, page_index: u32) -> Result<(PageAnalysis, PathBuf)> {
    let thumb = thumb_path(cache, page_index);
    let apath = analysis_path(cache, page_index);
    if thumb.exists() {
        if let Some(a) = std::fs::read_to_string(&apath).ok().and_then(|t| serde_json::from_str(&t).ok()) {
            return Ok((a, thumb));
        }
    }
    let a = analyse_page(doc, page_index)?;
    render_png(doc, page_index, THUMB_SIZE, &thumb)?;
    std::fs::write(&apath, serde_json::to_string(&a)?)?;
    Ok((a, thumb))
}

pub fn thumb_path(cache: &Path, page_index: u32) -> PathBuf {
    cache.join(format!("p{page_index:04}_t.png"))
}

pub fn large_path(cache: &Path, page_index: u32) -> PathBuf {
    cache.join(format!("p{page_index:04}_l.png"))
}

pub const THUMB_SIZE: f32 = 240.0;
pub const LARGE_SIZE: f32 = 2200.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fast_png_roundtrip_with_padded_rows() {
        let (w, h, stride) = (5u32, 3u32, 17usize); // 15 bytes of pixels + 2 padding per row
        let mut samples = vec![0xEEu8; stride * h as usize];
        for y in 0..h as usize {
            for x in 0..w as usize * 3 {
                samples[y * stride + x] = (y * 31 + x) as u8;
            }
        }
        let mut buf = Vec::new();
        write_png_fast(&mut buf, w, h, 3, stride, &samples).unwrap();
        let dec = png::Decoder::new(std::io::Cursor::new(buf));
        let mut reader = dec.read_info().unwrap();
        let mut out = vec![0u8; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut out).unwrap();
        assert_eq!((info.width, info.height, info.color_type), (w, h, png::ColorType::Rgb));
        for y in 0..h as usize {
            assert_eq!(&out[y * 15..y * 15 + 15], &samples[y * stride..y * stride + 15]);
        }
    }

    #[test]
    fn ink_ratio_detects_content_on_coloured_paper() {
        let (w, h) = (100, 100);
        let mut px = vec![0u8; w * h * 3];
        for p in px.chunks_mut(3) {
            p.copy_from_slice(&[200, 230, 255]); // light blue paper
        }
        assert!(ink_ratio(&px, w, h, 3, w * 3) < 0.0001);
        for y in 40..50 {
            for x in 20..80 {
                px[(y * w + x) * 3..(y * w + x) * 3 + 3].copy_from_slice(&[20, 20, 20]);
            }
        }
        let r = ink_ratio(&px, w, h, 3, w * 3);
        assert!(r > 0.05, "{r}");
    }
}
