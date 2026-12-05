mod backend;

use std::ffi::{CString, c_char, c_int, c_void};

use cxx_qt_lib::{QQmlApplicationEngine, QUrl};
use sortex_core::log;

unsafe extern "C" {
    fn sortex_app_new(argc: *mut c_int, argv: *mut *mut c_char, version: *const c_char) -> *mut c_void;
    fn sortex_app_exec() -> c_int;
    fn sortex_app_delete(app: *mut c_void);
    fn sortex_platform_setup();
}

const USAGE: &str = "Aufruf: sortex [OPTIONEN] [STAPEL.pdf … | BESCHREIBUNG.json]

Optionen:
  --log-level STUFE   err, warn (Standard), info oder debug
  --log-file DATEI    Protokoll zusätzlich an DATEI anhängen
  -h, --help          diese Hilfe";

/// Handle the logging options. Returns false if the program should exit.
fn parse_args() -> bool {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        let (name, inline) = match a.split_once('=') {
            Some((n, v)) if n.starts_with("--") => (n.to_string(), Some(v.to_string())),
            _ => (a.clone(), None),
        };
        let mut value = || {
            inline.clone().or_else(|| {
                i += 1;
                args.get(i).cloned()
            })
        };
        match name.as_str() {
            "-h" | "--help" => {
                println!("{USAGE}");
                return false;
            }
            "--log-level" => match value().as_deref().and_then(log::Level::parse) {
                Some(l) => log::set_level(l),
                None => {
                    eprintln!("--log-level erwartet err, warn, info oder debug\n\n{USAGE}");
                    return false;
                }
            },
            "--log-file" => match value() {
                Some(f) => {
                    if let Err(e) = log::set_file(std::path::Path::new(&f)) {
                        eprintln!("Protokolldatei {f} lässt sich nicht öffnen: {e}");
                    }
                }
                None => {
                    eprintln!("--log-file erwartet einen Dateinamen\n\n{USAGE}");
                    return false;
                }
            },
            _ => {}
        }
        i += 1;
    }
    true
}

fn main() {
    if !parse_args() {
        return;
    }
    log::info(format!("Sortex {} startet", sortex_core::VERSION));
    // QApplication wants argc/argv that outlive it, so they are leaked on purpose.
    let args: Vec<*mut c_char> = std::env::args_os()
        .map(|a| CString::new(a.as_encoded_bytes()).unwrap_or_default().into_raw())
        .chain(std::iter::once(std::ptr::null_mut()))
        .collect();
    let argc: &'static mut c_int = Box::leak(Box::new((args.len() - 1) as c_int));
    let argv: &'static mut [*mut c_char] = args.leak();
    let version = CString::new(sortex_core::VERSION).unwrap_or_default();
    let app = unsafe { sortex_app_new(argc, argv.as_mut_ptr(), version.as_ptr()) };
    unsafe { sortex_platform_setup() };
    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/de/sortex/app/qml/Main.qml"));
    }
    unsafe { sortex_app_exec() };
    // the engine must go before the application object
    drop(engine);
    unsafe { sortex_app_delete(app) };
}
