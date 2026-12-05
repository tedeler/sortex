mod backend;

use std::ffi::{CString, c_char, c_int, c_void};

use cxx_qt_lib::{QQmlApplicationEngine, QUrl};

unsafe extern "C" {
    fn sortex_app_new(argc: *mut c_int, argv: *mut *mut c_char, version: *const c_char) -> *mut c_void;
    fn sortex_app_exec() -> c_int;
    fn sortex_app_delete(app: *mut c_void);
    fn sortex_platform_setup();
}

fn main() {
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
