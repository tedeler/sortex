//! Sortex core: everything that does not depend on Qt.
//!
//! * [`model`]     – pages, categories, documents, undo/redo, validation
//! * [`filename`]  – the `JJJJ-MM-TT_keyword1_keyword2.pdf` naming scheme
//! * [`dates`]     – date suggestions from OCR text and date input parsing
//! * [`analysis`]  – rendering, blank page and rotation detection (MuPDF)
//! * [`export`]    – writing the single PDFs with the page stamp (lopdf)
//! * [`runfile`]   – run directory and `run.json`
//! * [`legacy`]    – import of Visual PDF Splitter project files
//! * [`paperless`] – REST client for Paperless-ngx
//! * [`settings`]  – persisted settings and the token in the system keyring
//! * [`log`]       – logging set from the command line
//! * [`update`]    – update check against GitHub/Gitea releases
//! * [`uploadsrc`] – reading a folder of named PDFs for the upload

pub mod analysis;
pub mod dates;
pub mod export;
pub mod filename;
pub mod legacy;
pub mod log;
pub mod model;
pub mod paperless;
pub mod runfile;
pub mod settings;
pub mod update;
pub mod uploadsrc;

pub const APP_NAME: &str = "Sortex";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
