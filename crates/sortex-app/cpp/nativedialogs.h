// Native dialogs for Sortex, built from Qt Widgets (QMessageBox, QFileDialog,
// QDialog with QFormLayout, QDialogButtonBox, QTreeWidget …).
//
// They open as real top-level windows in the desktop style (Breeze on KDE,
// otherwise Fusion with the system palette), instead of QML popups drawn into
// the main window. QML reaches them through the singleton "NativeDialogs".
//
// All dialogs are non-blocking: they open and call a JavaScript function when
// the user is done. No nested event loop runs while the Rust backend is on the
// stack, so backend calls from timers or worker threads cannot re-enter it.
#pragma once

#include <QtCore/QObject>
#include <QtCore/QPointer>
#include <QtCore/QVariant>
#include <QtGui/QPalette>
#include <QtQml/QJSValue>
#include <QtQml/qqmlregistration.h>

class QDialog;
class QJSEngine;
class QQmlEngine;
class QWidget;

class NativeDialogs : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    // true while one of these dialogs is open
    Q_PROPERTY(bool active READ active NOTIFY activeChanged)

public:
    explicit NativeDialogs(QJSEngine *engine, QObject *parent = nullptr);
    static NativeDialogs *create(QQmlEngine *qmlEngine, QJSEngine *jsEngine);

    bool active() const { return m_open > 0; }

    // --- files (QFileDialog; the KDE file dialog on Plasma)
    // callbacks get file:// URLs as strings
    Q_INVOKABLE void openFiles(const QString &title, const QString &filter, const QJSValue &done);
    // folder: file:// URL to start in, or "" for the last one
    Q_INVOKABLE void openFile(const QString &title, const QString &filter, const QString &folder, const QJSValue &done);
    Q_INVOKABLE void saveFile(const QString &title, const QString &filter, const QString &suffix, const QJSValue &done);
    Q_INVOKABLE void openFolder(const QString &title, const QJSValue &done);

    // --- message boxes (QMessageBox)
    // done() runs when the user picks okText
    Q_INVOKABLE void confirm(const QString &title, const QString &text, const QString &okText, const QJSValue &done);
    // done("restore" | "discard"); nothing when closed otherwise
    Q_INVOKABLE void restoreAutosave(const QString &text, const QJSValue &done);
    // done(true) to create the keywords, done(false) to correct them
    Q_INVOKABLE void newKeywords(const QVariantList &words, const QJSValue &done);
    // result of "Export prüfen"; toUpload() when the user wants to upload next
    Q_INVOKABLE void verifyResult(const QString &json, bool afterExtract, const QJSValue &toUpload);

    // --- dialogs (QDialog)
    // entries: [{source, name, suggestion}]; apply([{source, text}]) returns "" or an error
    Q_INVOKABLE void scanDates(const QString &title, const QVariantList &entries, const QJSValue &apply);
    // settings: Backend.settingsJson(); test(url, token); save(map) returns "" or an error
    Q_INVOKABLE void settings(const QString &json, const QJSValue &test, const QJSValue &save);
    Q_INVOKABLE void connectionTested(bool ok, const QString &text);
    // check() starts the update check, install() downloads and installs the newer
    // release; both answer through updateResult(). restart() after the dialog closed.
    Q_INVOKABLE void about(const QString &version, const QJSValue &check, const QJSValue &install, const QJSValue &restart);
    Q_INVOKABLE void updateResult(const QString &json);
    Q_INVOKABLE void shortcuts();
    // plan: Backend.exportPlan(); confirmed(); showRow(row) on double click
    Q_INVOKABLE void exportPreview(const QString &json, const QJSValue &confirmed, const QJSValue &showRow);
    // load() asks for the tags, they come back through uploadTags(); revert(id, name)
    Q_INVOKABLE void revertUpload(const QJSValue &load, const QJSValue &revert);
    Q_INVOKABLE void uploadTags(const QString &json);

    // Forced light/dark scheme: the same colours as the QML palette. An empty map
    // goes back to the system palette.
    Q_INVOKABLE void setPalette(const QVariantMap &colors);

Q_SIGNALS:
    void activeChanged();

private:
    void prepare(QDialog *dlg);
    QJSValue call(const QJSValue &fn, const QJSValueList &args = {});

    QJSEngine *m_engine = nullptr;
    int m_open = 0;
    bool m_paletteForced = false;
    QPalette m_systemPalette;
    QPointer<QDialog> m_settings;
    QPointer<QDialog> m_about;
    QPointer<QDialog> m_revert;
};
