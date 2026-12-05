//! Reading a folder (with sub folders) of named PDFs for the upload.

use crate::filename::{self, ParsedName};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct UploadItem {
    pub path: PathBuf,
    /// Path relative to the chosen folder, for display.
    pub relative: String,
    pub parsed: Result<ParsedName, String>,
}

impl UploadItem {
    /// Title in Paperless: the file name without extension. Paperless names
    /// the stored file after the title, so keyword order and `+` survive.
    pub fn title(&self) -> String {
        self.path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
    }
}

pub fn scan(dir: &Path) -> std::io::Result<Vec<UploadItem>> {
    let mut files = Vec::new();
    walk(dir, &mut files)?;
    files.sort();
    Ok(files
        .into_iter()
        .map(|path| {
            let relative = path.strip_prefix(dir).unwrap_or(&path).to_string_lossy().into_owned();
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let parsed = filename::parse_name(&name).map_err(|e| e.to_string());
            UploadItem { path, relative, parsed }
        })
        .collect())
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let ft = entry.file_type()?;
        if ft.is_dir() {
            walk(&path, out)?;
        } else if ft.is_file()
            && path.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
        {
            out.push(path);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_recursively() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("2025/sub")).unwrap();
        std::fs::write(d.path().join("2025-01-01_A_B.pdf"), b"x").unwrap();
        std::fs::write(d.path().join("2025/sub/2025-02-02_C.PDF"), b"x").unwrap();
        std::fs::write(d.path().join("2025/notes.txt"), b"x").unwrap();
        std::fs::write(d.path().join("2025/scan.pdf"), b"x").unwrap();
        let items = scan(d.path()).unwrap();
        assert_eq!(items.len(), 3);
        assert_eq!(items.iter().filter(|i| i.parsed.is_ok()).count(), 2);
        assert_eq!(items[0].relative, "2025/scan.pdf");
        assert!(items[0].parsed.is_err());
        assert_eq!(items[2].title(), "2025-01-01_A_B");
    }
}
