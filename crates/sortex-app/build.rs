use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

fn main() {
    let qml = [
        "qml/Main.qml",
        "qml/PageTable.qml",
        "qml/PageRow.qml",
        "qml/PageViewer.qml",
        "qml/UploadPage.qml",
        "qml/SettingsDialog.qml",
        "qml/AboutDialog.qml",
        "qml/ScanDateDialog.qml",
        "qml/KeywordDialog.qml",
        "qml/RevertDialog.qml",
        "qml/ShortcutsDialog.qml",
        "qml/ExportPreviewDialog.qml",
        "qml/VerifyDialog.qml",
        "qml/SxTheme.qml",
    ];
    let files: Vec<QmlFile> = qml.iter().map(|f| QmlFile::from(*f)).collect();
    CxxQtBuilder::new_qml_module(QmlModule::new("de.sortex.app").qml_files(files))
        .qt_module("Quick")
        .qt_module("Gui")
        .qt_module("Widgets")
        .qrc_resources(["assets/sortex.svg"])
        .files(["src/backend.rs"])
        .cpp_file("cpp/platform.cpp")
        .build();
}
