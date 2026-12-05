mod backend;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

unsafe extern "C" {
    fn sortex_platform_setup();
}

fn main() {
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
