mod backend;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use sortex_core::log;

unsafe extern "C" {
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
    // Material style (light/dark switchable); can be overridden from outside.
    if std::env::var_os("QT_QUICK_CONTROLS_STYLE").is_none() {
        unsafe { std::env::set_var("QT_QUICK_CONTROLS_STYLE", "Material") };
    }
    let mut app = QGuiApplication::new();
    if let Some(mut app) = app.as_mut() {
        app.as_mut().set_application_name(&QString::from("Sortex"));
        app.as_mut().set_organization_name(&QString::from("sortex"));
        app.as_mut().set_organization_domain(&QString::from("sortex.de"));
        app.as_mut().set_application_version(&QString::from(sortex_core::VERSION));
    }
    unsafe { sortex_platform_setup() };
    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/de/sortex/app/qml/Main.qml"));
    }
    if let Some(app) = app.as_mut() {
        app.exec();
    }
}
