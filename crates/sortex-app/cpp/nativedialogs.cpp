#include "nativedialogs.h"

#include <QtCore/QDate>
#include <QtCore/QJsonArray>
#include <QtCore/QJsonDocument>
#include <QtCore/QJsonObject>
#include <QtCore/QUrl>
#include <QtGui/QFontDatabase>
#include <QtGui/QGuiApplication>
#include <QtGui/QIcon>
#include <QtGui/QWindow>
#include <QtQml/QJSEngine>
#include <QtQml/QQmlEngine>
#include <QtWidgets/QApplication>
#include <QtWidgets/QCheckBox>
#include <QtWidgets/QComboBox>
#include <QtWidgets/QDateEdit>
#include <QtWidgets/QDialog>
#include <QtWidgets/QDialogButtonBox>
#include <QtWidgets/QFileDialog>
#include <QtWidgets/QFormLayout>
#include <QtWidgets/QGroupBox>
#include <QtWidgets/QHBoxLayout>
#include <QtWidgets/QHeaderView>
#include <QtWidgets/QLabel>
#include <QtWidgets/QLineEdit>
#include <QtWidgets/QMessageBox>
#include <QtWidgets/QProgressBar>
#include <QtWidgets/QPushButton>
#include <QtWidgets/QSlider>
#include <QtWidgets/QStyle>
#include <QtWidgets/QTreeWidget>
#include <QtWidgets/QVBoxLayout>

namespace {

// The QML main window, so the dialogs open centred above it and stay on top of it.
QWindow *mainWindow()
{
    QWindow *w = QGuiApplication::focusWindow();
    while (w && w->transientParent())
        w = w->transientParent();
    if (w)
        return w;
    const auto windows = QGuiApplication::topLevelWindows();
    for (QWindow *t : windows)
        if (t->isVisible() && !t->transientParent())
            return t;
    return nullptr;
}

QJsonObject parseObject(const QString &json)
{
    return QJsonDocument::fromJson(json.toUtf8()).object();
}

QPushButton *setButtonText(QDialogButtonBox *box, QDialogButtonBox::StandardButton which, const QString &text)
{
    QPushButton *b = box->button(which);
    if (b)
        b->setText(text);
    return b;
}

// A short hint below a field, like KDE settings pages show them.
QLabel *hintLabel(const QString &text)
{
    auto *l = new QLabel(text);
    l->setWordWrap(true);
    QFont f = l->font();
    f.setPointSizeF(f.pointSizeF() * 0.9);
    l->setFont(f);
    l->setEnabled(false); // drawn in the inactive text colour of the style
    return l;
}

// An icon from the style in front of a wrapped text.
QWidget *noteRow(QStyle::StandardPixmap icon, const QString &text)
{
    auto *w = new QWidget;
    auto *row = new QHBoxLayout(w);
    row->setContentsMargins(0, 0, 0, 0);
    auto *i = new QLabel;
    const int size = w->style()->pixelMetric(QStyle::PM_SmallIconSize);
    i->setPixmap(w->style()->standardIcon(icon).pixmap(size, size));
    i->setAlignment(Qt::AlignTop);
    auto *l = new QLabel(text);
    l->setWordWrap(true);
    row->addWidget(i);
    row->addWidget(l, 1);
    return w;
}

void setResultColor(QLabel *label, bool ok)
{
    QPalette p = label->palette();
    p.setColor(QPalette::WindowText, ok ? QColor(0x27, 0xae, 0x60) : QColor(0xda, 0x44, 0x53));
    label->setPalette(p);
}

QFont boldFont(QFont f)
{
    f.setBold(true);
    return f;
}

} // namespace

NativeDialogs::NativeDialogs(QJSEngine *engine, QObject *parent)
    : QObject(parent)
    , m_engine(engine)
{
}

NativeDialogs *NativeDialogs::create(QQmlEngine *, QJSEngine *jsEngine)
{
    return new NativeDialogs(jsEngine);
}

void NativeDialogs::prepare(QDialog *dlg)
{
    dlg->setWindowModality(Qt::ApplicationModal);
    // a real window of its own, placed by the window manager above the main window
    dlg->winId();
    if (QWindow *parent = mainWindow())
        dlg->windowHandle()->setTransientParent(parent);
    connect(dlg, &QDialog::finished, dlg, &QObject::deleteLater);
    ++m_open;
    Q_EMIT activeChanged();
    connect(dlg, &QObject::destroyed, this, [this] {
        --m_open;
        Q_EMIT activeChanged();
    });
}

QJSValue NativeDialogs::call(const QJSValue &fn, const QJSValueList &args)
{
    if (!fn.isCallable())
        return {};
    QJSValue result = fn.call(args);
    if (result.isError())
        qWarning("Sortex: %s", qPrintable(result.toString()));
    return result;
}

// ------------------------------------------------------------ files

void NativeDialogs::openFiles(const QString &title, const QString &filter, const QJSValue &done)
{
    auto *dlg = new QFileDialog(nullptr, title, QString(), filter);
    dlg->setFileMode(QFileDialog::ExistingFiles);
    dlg->setAcceptMode(QFileDialog::AcceptOpen);
    prepare(dlg);
    connect(dlg, &QFileDialog::urlsSelected, this, [this, done](const QList<QUrl> &urls) {
        QStringList list;
        for (const QUrl &u : urls)
            list << u.toString();
        call(done, {m_engine->toScriptValue(list)});
    });
    dlg->open();
}

void NativeDialogs::openFile(const QString &title, const QString &filter, const QString &folder, const QJSValue &done)
{
    auto *dlg = new QFileDialog(nullptr, title, QString(), filter);
    if (!folder.isEmpty())
        dlg->setDirectoryUrl(QUrl(folder));
    dlg->setFileMode(QFileDialog::ExistingFile);
    dlg->setAcceptMode(QFileDialog::AcceptOpen);
    prepare(dlg);
    connect(dlg, &QFileDialog::urlSelected, this, [this, done](const QUrl &url) { call(done, {url.toString()}); });
    dlg->open();
}

void NativeDialogs::saveFile(const QString &title, const QString &filter, const QString &suffix, const QJSValue &done)
{
    auto *dlg = new QFileDialog(nullptr, title, QString(), filter);
    dlg->setFileMode(QFileDialog::AnyFile);
    dlg->setAcceptMode(QFileDialog::AcceptSave);
    dlg->setDefaultSuffix(suffix);
    prepare(dlg);
    connect(dlg, &QFileDialog::urlSelected, this, [this, done](const QUrl &url) { call(done, {url.toString()}); });
    dlg->open();
}

void NativeDialogs::openFolder(const QString &title, const QJSValue &done)
{
    auto *dlg = new QFileDialog(nullptr, title);
    dlg->setFileMode(QFileDialog::Directory);
    dlg->setOption(QFileDialog::ShowDirsOnly, true);
    prepare(dlg);
    connect(dlg, &QFileDialog::urlSelected, this, [this, done](const QUrl &url) { call(done, {url.toString()}); });
    dlg->open();
}

// ------------------------------------------------------------ message boxes

void NativeDialogs::confirm(const QString &title, const QString &text, const QString &okText, const QJSValue &done)
{
    auto *box = new QMessageBox(QMessageBox::Question, title, text);
    QPushButton *ok = box->addButton(okText, QMessageBox::AcceptRole);
    QPushButton *cancel = box->addButton(QStringLiteral("Abbrechen"), QMessageBox::RejectRole);
    cancel->setIcon(QIcon::fromTheme(QStringLiteral("dialog-cancel")));
    box->setDefaultButton(ok);
    box->setEscapeButton(cancel);
    prepare(box);
    connect(box, &QMessageBox::finished, this, [this, box, ok, done] {
        if (box->clickedButton() == ok)
            call(done);
    });
    box->open();
}

void NativeDialogs::restoreAutosave(const QString &text, const QJSValue &done)
{
    auto *box = new QMessageBox(QMessageBox::Question, QStringLiteral("Bearbeitung wiederherstellen?"), text);
    box->setInformativeText(QStringLiteral("Mit „Verwerfen“ wird die automatische Sicherung gelöscht."));
    QPushButton *restore = box->addButton(QStringLiteral("Weiterarbeiten"), QMessageBox::AcceptRole);
    restore->setIcon(QIcon::fromTheme(QStringLiteral("document-revert")));
    QPushButton *discard = box->addButton(QStringLiteral("Verwerfen"), QMessageBox::DestructiveRole);
    discard->setIcon(QIcon::fromTheme(QStringLiteral("edit-delete")));
    box->setDefaultButton(restore);
    prepare(box);
    connect(box, &QMessageBox::finished, this, [this, box, restore, discard, done] {
        if (box->clickedButton() == restore)
            call(done, {QStringLiteral("restore")});
        else if (box->clickedButton() == discard)
            call(done, {QStringLiteral("discard")});
    });
    box->open();
}

void NativeDialogs::newKeywords(const QVariantList &words, const QJSValue &done)
{
    QStringList list;
    for (const QVariant &w : words)
        list << QStringLiteral("<b>%1</b>").arg(w.toString().toHtmlEscaped());
    auto *box = new QMessageBox(QMessageBox::Question, QStringLiteral("Neue Keywords anlegen?"),
                                (words.size() == 1 ? QStringLiteral("Dieses Keyword gibt es in Paperless noch nicht:")
                                                   : QStringLiteral("Diese Keywords gibt es in Paperless noch nicht:"))
                                    + QStringLiteral("<br><br>") + list.join(QStringLiteral(", ")));
    box->setTextFormat(Qt::RichText);
    box->setInformativeText(QStringLiteral("Tippfehler? Mit „Korrigieren“ geht es zurück in das Feld."));
    QPushButton *create = box->addButton(QStringLiteral("Anlegen"), QMessageBox::AcceptRole);
    create->setIcon(QIcon::fromTheme(QStringLiteral("list-add")));
    QPushButton *fix = box->addButton(QStringLiteral("Korrigieren"), QMessageBox::RejectRole);
    fix->setIcon(QIcon::fromTheme(QStringLiteral("document-edit")));
    box->setDefaultButton(create);
    box->setEscapeButton(fix);
    prepare(box);
    connect(box, &QMessageBox::finished, this, [this, box, create, done] {
        call(done, {box->clickedButton() == create});
    });
    box->open();
}

void NativeDialogs::verifyResult(const QString &json, bool afterExtract, const QJSValue &toUpload)
{
    const QJsonObject r = parseObject(json);
    const QString title = afterExtract ? QStringLiteral("Extrahiert") : QStringLiteral("Export prüfen");
    auto *box = new QMessageBox;
    box->setWindowTitle(title);
    if (r.contains(QStringLiteral("error"))) {
        box->setIcon(QMessageBox::Critical);
        box->setText(r.value(QStringLiteral("error")).toString());
    } else {
        const bool ok = r.value(QStringLiteral("ok")).toBool();
        const QJsonArray problems = r.value(QStringLiteral("problems")).toArray();
        box->setIcon(ok ? QMessageBox::Information : QMessageBox::Warning);
        box->setText(ok ? QStringLiteral("Alle Dokumente sind vollständig geschrieben.")
                        : QStringLiteral("%1 Abweichung(en) zwischen run.json und den Dateien.").arg(problems.size()));
        auto num = [&r](const char *key) {
            const QJsonValue v = r.value(QLatin1String(key));
            return v.isUndefined() ? QString() : QString::number(v.toInt());
        };
        QString info = QStringLiteral("<p>%1</p>"
                                      "<table cellspacing=\"0\" cellpadding=\"2\">"
                                      "<tr><td></td><td align=\"right\">&nbsp;&nbsp;erwartet</td><td align=\"right\">&nbsp;&nbsp;gefunden</td></tr>"
                                      "<tr><td>Dokumente</td><td align=\"right\">%2</td><td align=\"right\">%3</td></tr>"
                                      "<tr><td>Seiten</td><td align=\"right\">%4</td><td align=\"right\">%5</td></tr>"
                                      "</table>")
                           .arg(r.value(QStringLiteral("runDir")).toString().toHtmlEscaped(), num("expectedDocuments"),
                                num("foundDocuments"), num("expectedPages"), num("foundPages"));
        if (afterExtract)
            info += QStringLiteral("<p>Neben run.json liegen bericht.csv (Liste der Dokumente) und, falls es gelöschte "
                                   "Seiten gibt, geloeschte-seiten.pdf. Jetzt zum Upload wechseln?</p>");
        box->setInformativeText(info);
        if (!problems.isEmpty()) {
            QStringList lines;
            for (const QJsonValue &p : problems)
                lines << QStringLiteral("• ") + p.toString();
            box->setDetailedText(lines.join(QLatin1Char('\n')));
        }
    }
    QPushButton *upload = nullptr;
    if (afterExtract) {
        upload = box->addButton(QStringLiteral("Zum Upload"), QMessageBox::AcceptRole);
        upload->setIcon(QIcon::fromTheme(QStringLiteral("cloud-upload"), QIcon::fromTheme(QStringLiteral("go-next"))));
        box->setDefaultButton(upload);
    }
    QPushButton *close = box->addButton(QMessageBox::Close);
    close->setText(QStringLiteral("Schließen"));
    if (!afterExtract)
        box->setDefaultButton(close);
    box->setEscapeButton(close);
    prepare(box);
    connect(box, &QMessageBox::finished, this, [this, box, upload, toUpload] {
        if (upload && box->clickedButton() == upload)
            call(toUpload);
    });
    box->open();
}

// ------------------------------------------------------------ scan dates

void NativeDialogs::scanDates(const QString &title, const QVariantList &entries, const QJSValue &apply)
{
    auto *dlg = new QDialog;
    dlg->setWindowTitle(title);
    auto *main = new QVBoxLayout(dlg);

    auto *intro = new QLabel(QStringLiteral(
        "Das Scan-Datum wird zusammen mit der Seitennummer unten auf jede Seite gedruckt; "
        "ohne Scan-Datum ist kein Extrahieren möglich."));
    intro->setWordWrap(true);
    main->addWidget(intro);

    auto *form = new QFormLayout;
    form->setFieldGrowthPolicy(QFormLayout::FieldsStayAtSizeHint);
    QList<QPair<int, QDateEdit *>> fields;
    bool missing = false;
    for (const QVariant &v : entries) {
        const QVariantMap e = v.toMap();
        auto *edit = new QDateEdit;
        edit->setCalendarPopup(true);
        edit->setDisplayFormat(QStringLiteral("dd.MM.yyyy"));
        edit->setMinimumDate(QDate(1990, 1, 1));
        edit->setMaximumDate(QDate::currentDate().addDays(1));
        const QDate d = QDate::fromString(e.value(QStringLiteral("suggestion")).toString(), QStringLiteral("dd.MM.yyyy"));
        // without a suggestion today's date is shown, the user has to confirm it
        edit->setDate(d.isValid() ? d : QDate::currentDate());
        missing = missing || !d.isValid();
        auto *label = new QLabel(e.value(QStringLiteral("name")).toString() + QLatin1Char(':'));
        label->setBuddy(edit);
        form->addRow(label, edit);
        fields.append({e.value(QStringLiteral("source")).toInt(), edit});
    }
    main->addLayout(form);
    main->addWidget(hintLabel(missing ? QStringLiteral("Ohne Vorschlag steht dort das heutige Datum; bitte das Datum des Scans eintragen.")
                                      : QStringLiteral("Vorgeschlagen ist das Änderungsdatum der Datei.")));

    QWidget *error = noteRow(QStyle::SP_MessageBoxCritical, QString());
    auto *errorText = error->findChildren<QLabel *>().last();
    error->hide();
    main->addWidget(error);

    auto *buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel);
    setButtonText(buttons, QDialogButtonBox::Ok, QStringLiteral("Übernehmen"));
    setButtonText(buttons, QDialogButtonBox::Cancel, QStringLiteral("Später"));
    main->addWidget(buttons);
    connect(buttons, &QDialogButtonBox::rejected, dlg, &QDialog::reject);
    connect(buttons, &QDialogButtonBox::accepted, dlg, [this, dlg, fields, apply, error, errorText] {
        QVariantList list;
        for (const auto &[source, edit] : fields)
            list << QVariantMap{{QStringLiteral("source"), source},
                                {QStringLiteral("text"), edit->date().toString(QStringLiteral("dd.MM.yyyy"))}};
        const QString err = call(apply, {m_engine->toScriptValue(list)}).toString();
        if (err.isEmpty()) {
            dlg->accept();
        } else {
            errorText->setText(err);
            error->show();
        }
    });

    prepare(dlg);
    dlg->resize(qMax(dlg->sizeHint().width(), 520), dlg->sizeHint().height());
    dlg->open();
    if (!fields.isEmpty())
        fields.first().second->setFocus();
}

// ------------------------------------------------------------ settings

void NativeDialogs::settings(const QString &json, const QJSValue &test, const QJSValue &save)
{
    if (m_settings) {
        m_settings->raise();
        m_settings->activateWindow();
        return;
    }
    const QJsonObject s = parseObject(json);
    auto *dlg = new QDialog;
    m_settings = dlg;
    dlg->setWindowTitle(QStringLiteral("Einstellungen"));
    auto *main = new QVBoxLayout(dlg);

    // Paperless-ngx
    auto *paperless = new QGroupBox(QStringLiteral("Paperless-ngx"));
    auto *pf = new QFormLayout(paperless);
    auto *url = new QLineEdit(s.value(QStringLiteral("paperless_url")).toString());
    url->setPlaceholderText(QStringLiteral("http://paperless.local:8000"));
    url->setClearButtonEnabled(true);
    pf->addRow(QStringLiteral("&Adresse:"), url);

    const bool hasToken = s.value(QStringLiteral("hasToken")).toBool();
    auto *token = new QLineEdit;
    token->setEchoMode(QLineEdit::Password);
    token->setPlaceholderText(hasToken ? QStringLiteral("gespeichert – leer lassen, um ihn zu behalten")
                                       : QStringLiteral("Token aus Paperless (Profil → API-Token)"));
    auto *tokenBox = new QWidget;
    auto *tokenCol = new QVBoxLayout(tokenBox);
    tokenCol->setContentsMargins(0, 0, 0, 0);
    tokenCol->addWidget(token);
    tokenCol->addWidget(hintLabel(s.value(QStringLiteral("keyringAvailable")).toBool()
                                      ? QStringLiteral("Der Token liegt im Schlüsselbund des Systems (KWallet), nie in einer Datei.")
                                      : QStringLiteral("Schlüsselbund nicht erreichbar: der Token gilt nur bis zum Beenden.")));
    auto *removeToken = new QCheckBox(QStringLiteral("Gespeicherten Token &entfernen"));
    removeToken->setVisible(hasToken);
    tokenCol->addWidget(removeToken);
    pf->addRow(QStringLiteral("API-&Token:"), tokenBox);
    if (auto *l = qobject_cast<QLabel *>(pf->labelForField(tokenBox)))
        l->setBuddy(token);

    auto *testRow = new QHBoxLayout;
    auto *testBtn = new QPushButton(QIcon::fromTheme(QStringLiteral("network-connect")), QStringLiteral("&Verbindung testen"));
    auto *testResult = new QLabel;
    testResult->setObjectName(QStringLiteral("testResult"));
    testResult->setWordWrap(true);
    testRow->addWidget(testBtn);
    testRow->addWidget(testResult, 1);
    pf->addRow(QString(), testRow);
    connect(testBtn, &QPushButton::clicked, dlg, [this, url, token, testResult, test] {
        testResult->setPalette(QPalette());
        testResult->setText(QStringLiteral("Prüfe …"));
        call(test, {url->text().trimmed(), token->text()});
    });
    main->addWidget(paperless);

    // Aufteilen
    auto *split = new QGroupBox(QStringLiteral("Aufteilen"));
    auto *sf = new QFormLayout(split);
    auto *outDir = new QLineEdit(s.value(QStringLiteral("output_dir")).toString());
    auto *outRow = new QHBoxLayout;
    auto *choose = new QPushButton(QIcon::fromTheme(QStringLiteral("document-open-folder")), QStringLiteral("Aus&wählen …"));
    outRow->addWidget(outDir, 1);
    outRow->addWidget(choose);
    sf->addRow(QStringLiteral("A&usgabeverzeichnis:"), outRow);
    if (auto *l = qobject_cast<QLabel *>(sf->labelForField(outRow)))
        l->setBuddy(outDir);
    connect(choose, &QPushButton::clicked, dlg, [dlg, outDir] {
        auto *fd = new QFileDialog(dlg, QStringLiteral("Standard-Ausgabeverzeichnis"), outDir->text());
        fd->setFileMode(QFileDialog::Directory);
        fd->setOption(QFileDialog::ShowDirsOnly, true);
        connect(fd, &QFileDialog::finished, fd, &QObject::deleteLater);
        connect(fd, &QFileDialog::fileSelected, outDir, &QLineEdit::setText);
        fd->open();
    });

    auto *blankRow = new QHBoxLayout;
    auto *blank = new QSlider(Qt::Horizontal);
    blank->setRange(1, 10);
    blank->setPageStep(1);
    blank->setTickPosition(QSlider::TicksBelow);
    blank->setValue(s.value(QStringLiteral("blank_sensitivity")).toInt(5));
    auto *blankValue = new QLabel(QString::number(blank->value()));
    blankValue->setMinimumWidth(blankValue->fontMetrics().horizontalAdvance(QStringLiteral("10")));
    blankValue->setAlignment(Qt::AlignRight | Qt::AlignVCenter);
    connect(blank, &QSlider::valueChanged, blankValue, [blankValue](int v) { blankValue->setNum(v); });
    blankRow->addWidget(new QLabel(QStringLiteral("streng")));
    blankRow->addWidget(blank, 1);
    blankRow->addWidget(new QLabel(QStringLiteral("großzügig")));
    blankRow->addWidget(blankValue);
    sf->addRow(QStringLiteral("&Leerseiten-Erkennung:"), blankRow);
    if (auto *l = qobject_cast<QLabel *>(sf->labelForField(blankRow)))
        l->setBuddy(blank);
    main->addWidget(split);

    // Darstellung
    auto *look = new QGroupBox(QStringLiteral("Darstellung"));
    auto *lf = new QFormLayout(look);
    auto *theme = new QComboBox;
    theme->addItem(QStringLiteral("Wie das System"), QStringLiteral("system"));
    theme->addItem(QStringLiteral("Hell"), QStringLiteral("light"));
    theme->addItem(QStringLiteral("Dunkel"), QStringLiteral("dark"));
    theme->setCurrentIndex(qMax(0, theme->findData(s.value(QStringLiteral("theme")).toString())));
    lf->addRow(QStringLiteral("&Farbschema:"), theme);
    main->addWidget(look);

    // Updates
    auto *updates = new QGroupBox(QStringLiteral("Updates"));
    auto *uf = new QFormLayout(updates);
    auto *updateUrl = new QLineEdit(s.value(QStringLiteral("update_url")).toString());
    updateUrl->setPlaceholderText(QStringLiteral("https://github.com/tedeler/sortex"));
    uf->addRow(QStringLiteral("&Repository:"), updateUrl);
    main->addWidget(updates);

    // the labels of all groups get the same width, like one long form
    int labelWidth = 0;
    const QList<QFormLayout *> forms{pf, sf, lf, uf};
    for (QFormLayout *f : forms)
        for (int i = 0; i < f->rowCount(); ++i)
            if (QLayoutItem *it = f->itemAt(i, QFormLayout::LabelRole))
                labelWidth = qMax(labelWidth, it->sizeHint().width());
    for (QFormLayout *f : forms)
        for (int i = 0; i < f->rowCount(); ++i)
            if (QLayoutItem *it = f->itemAt(i, QFormLayout::LabelRole))
                if (it->widget())
                    it->widget()->setMinimumWidth(labelWidth);

    main->addStretch(1);
    auto *buttons = new QDialogButtonBox(QDialogButtonBox::Save | QDialogButtonBox::Cancel);
    setButtonText(buttons, QDialogButtonBox::Save, QStringLiteral("Speichern"));
    setButtonText(buttons, QDialogButtonBox::Cancel, QStringLiteral("Abbrechen"));
    main->addWidget(buttons);
    connect(buttons, &QDialogButtonBox::rejected, dlg, &QDialog::reject);
    connect(buttons, &QDialogButtonBox::accepted, dlg, [this, dlg, url, token, removeToken, outDir, blank, theme, updateUrl, save] {
        const QVariantMap out{
            {QStringLiteral("paperless_url"), url->text().trimmed()},
            {QStringLiteral("output_dir"), outDir->text().trimmed()},
            {QStringLiteral("blank_sensitivity"), blank->value()},
            {QStringLiteral("theme"), theme->currentData().toString()},
            {QStringLiteral("update_url"), updateUrl->text().trimmed()},
            {QStringLiteral("token"), token->text()},
            {QStringLiteral("removeToken"), removeToken->isChecked()},
        };
        const QString err = call(save, {m_engine->toScriptValue(out)}).toString();
        if (err.isEmpty())
            dlg->accept();
        else
            QMessageBox::warning(dlg, QStringLiteral("Einstellungen"), err);
    });

    prepare(dlg);
    dlg->resize(qMax(dlg->sizeHint().width(), 640), dlg->sizeHint().height());
    dlg->open();
    url->setFocus();
}

void NativeDialogs::connectionTested(bool ok, const QString &text)
{
    if (!m_settings)
        return;
    if (auto *l = m_settings->findChild<QLabel *>(QStringLiteral("testResult"))) {
        l->setText(text);
        setResultColor(l, ok);
    }
}

// ------------------------------------------------------------ about

void NativeDialogs::about(const QString &version, const QJSValue &check, const QJSValue &install, const QJSValue &restart)
{
    auto *dlg = new QDialog;
    m_about = dlg;
    dlg->setWindowTitle(QStringLiteral("Über Sortex"));
    auto *main = new QVBoxLayout(dlg);
    auto *top = new QHBoxLayout;
    auto *icon = new QLabel;
    icon->setPixmap(QGuiApplication::windowIcon().pixmap(96, 96));
    icon->setAlignment(Qt::AlignTop);
    top->addWidget(icon);
    top->addSpacing(12);

    auto *col = new QVBoxLayout;
    auto *name = new QLabel(QStringLiteral("Sortex"));
    QFont f = name->font();
    f.setPointSizeF(f.pointSizeF() * 1.8);
    f.setBold(true);
    name->setFont(f);
    col->addWidget(name);
    col->addWidget(new QLabel(QStringLiteral("Version %1").arg(version)));
    auto *desc = new QLabel(QStringLiteral("Stapel-Scans aufteilen, taggen und an Paperless-ngx übergeben."));
    desc->setWordWrap(true);
    col->addWidget(desc);
    col->addSpacing(8);
    auto *checkRow = new QHBoxLayout;
    auto *checkBtn = new QPushButton(QIcon::fromTheme(QStringLiteral("system-software-update")),
                                     QStringLiteral("Nach &Updates suchen"));
    checkBtn->setObjectName(QStringLiteral("checkButton"));
    checkRow->addWidget(checkBtn);
    checkRow->addStretch(1);
    col->addLayout(checkRow);
    auto *result = new QLabel;
    result->setObjectName(QStringLiteral("updateResult"));
    result->setWordWrap(true);
    result->setTextFormat(Qt::RichText);
    result->setOpenExternalLinks(true);
    result->hide();
    col->addWidget(result);
    auto *progress = new QProgressBar;
    progress->setObjectName(QStringLiteral("updateProgress"));
    progress->setRange(0, 1000);
    progress->setTextVisible(false);
    progress->hide();
    col->addWidget(progress);
    auto *actionRow = new QHBoxLayout;
    auto *installBtn = new QPushButton(QIcon::fromTheme(QStringLiteral("download")),
                                       QStringLiteral("Update &installieren"));
    installBtn->setObjectName(QStringLiteral("installButton"));
    installBtn->hide();
    actionRow->addWidget(installBtn);
    auto *restartBtn = new QPushButton(QIcon::fromTheme(QStringLiteral("view-refresh")),
                                       QStringLiteral("Sortex &neu starten"));
    restartBtn->setObjectName(QStringLiteral("restartButton"));
    restartBtn->hide();
    actionRow->addWidget(restartBtn);
    actionRow->addStretch(1);
    col->addLayout(actionRow);
    col->addSpacing(8);
    col->addWidget(hintLabel(QStringLiteral("Lizenz: GPL-3.0-or-later · PDF-Darstellung: MuPDF (AGPL)")));
    col->addStretch(1);
    top->addLayout(col, 1);
    main->addLayout(top);

    connect(checkBtn, &QPushButton::clicked, dlg, [this, checkBtn, result, check] {
        checkBtn->setEnabled(false);
        checkBtn->setText(QStringLiteral("Suche …"));
        result->hide();
        call(check);
    });
    connect(installBtn, &QPushButton::clicked, dlg, [this, installBtn, checkBtn, install] {
        installBtn->setEnabled(false);
        checkBtn->setEnabled(false);
        call(install);
    });
    connect(restartBtn, &QPushButton::clicked, dlg, [this, dlg, restart] {
        dlg->accept();
        call(restart);
    });

    auto *buttons = new QDialogButtonBox(QDialogButtonBox::Close);
    setButtonText(buttons, QDialogButtonBox::Close, QStringLiteral("Schließen"));
    connect(buttons, &QDialogButtonBox::rejected, dlg, &QDialog::reject);
    main->addWidget(buttons);

    prepare(dlg);
    dlg->setMinimumWidth(460);
    dlg->open();
}

void NativeDialogs::updateResult(const QString &json)
{
    if (!m_about)
        return;
    const QJsonObject r = parseObject(json);
    auto *btn = m_about->findChild<QPushButton *>(QStringLiteral("checkButton"));
    auto *label = m_about->findChild<QLabel *>(QStringLiteral("updateResult"));
    auto *progress = m_about->findChild<QProgressBar *>(QStringLiteral("updateProgress"));
    auto *install = m_about->findChild<QPushButton *>(QStringLiteral("installButton"));
    auto *restart = m_about->findChild<QPushButton *>(QStringLiteral("restartButton"));
    if (!btn || !label || !progress || !install || !restart)
        return;
    const auto esc = [&r](const char *key) { return r.value(QLatin1String(key)).toString().toHtmlEscaped(); };
    QString text;
    const QString phase = r.value(QStringLiteral("phase")).toString();
    if (phase.isEmpty()) {
        // answer of the update check
        btn->setEnabled(true);
        btn->setText(QStringLiteral("Nach &Updates suchen"));
        install->hide();
        install->setEnabled(true);
        restart->hide();
        progress->hide();
        if (!r.value(QStringLiteral("ok")).toBool())
            text = esc("error");
        else if (r.value(QStringLiteral("newer")).toBool()) {
            text = QStringLiteral("Version %1 ist verfügbar. <a href=\"%2\">Zum Release</a>").arg(esc("latest"), esc("url"));
            if (r.value(QStringLiteral("installable")).toBool())
                install->show();
            else if (!esc("hint").isEmpty())
                text += QStringLiteral("<br>") + esc("hint");
        } else
            text = QStringLiteral("Sortex ist aktuell (%1).").arg(esc("latest"));
    } else if (phase == QLatin1String("download")) {
        btn->setEnabled(false);
        install->setEnabled(false);
        progress->setRange(0, 1000);
        progress->setValue(int(r.value(QStringLiteral("progress")).toDouble() * 1000));
        progress->show();
        text = QStringLiteral("Update wird heruntergeladen …");
    } else if (phase == QLatin1String("install")) {
        progress->setRange(0, 0); // busy
        progress->show();
        text = QStringLiteral("Update wird installiert. Bitte im Systemdialog das Passwort eingeben …");
    } else if (phase == QLatin1String("done")) {
        progress->hide();
        install->hide();
        btn->setEnabled(true);
        restart->show();
        restart->setFocus();
        text = QStringLiteral("Update installiert. Nach einem Neustart ist die neue Version aktiv.");
    } else { // error
        progress->hide();
        install->setEnabled(true);
        btn->setEnabled(true);
        text = esc("error");
    }
    label->setText(text);
    label->show();
    m_about->adjustSize();
}

// ------------------------------------------------------------ shortcuts

void NativeDialogs::shortcuts()
{
    struct Entry { const char *keys; const char *what; };
    struct Group { const char *title; QList<Entry> entries; };
    const QList<Group> groups{
        {"Seiten einordnen",
         {{"F", "Erste Seite (beginnt ein Dokument)"},
          {"S", "Folgeseite"},
          {"X", "Löschen"},
          {"↓ / ↑", "Nächste / vorherige Seite, gelöschte werden übersprungen"},
          {"Strg+↓ / Strg+↑", "Seite für Seite, auch gelöschte"},
          {"Umschalt+↓ / ↑", "Auswahl erweitern"},
          {"Bild↓ / Bild↑, Pos1 / Ende", "Größere Sprünge"},
          {"N", "Nächste unvollständige erste Seite"},
          {"Alt+↑ / Alt+↓", "Seite (Auswahl) nach oben / unten verschieben; mit der Maus: Nummer ziehen"},
          {"Strg+Alt+1 … 4", "Filter: alle / Ausgabe / gelöscht / erste Seiten"},
          {"Strg+Alt+↑ / ↓", "Stapel nach oben / unten; mit der Maus: Stapelkopf ziehen"},
          {"Strg+Alt+← / →", "Stapel einklappen / ausklappen; mit der Maus: Klick auf den Stapelkopf"},
          {"Rechtsklick", "Kontextmenü der Seite"}}},
        {"Zellen",
         {{"← / → oder Tab", "Spalte wechseln (Seite, Datum, Keywords)"},
          {"Enter / F2", "Zelle bearbeiten"},
          {"Ziffer (im Datum)", "Datumseingabe beginnt direkt mit der Ziffer"},
          {"Enter", "Übernehmen"},
          {"Tab (im Datum)", "Übernehmen und weiter zu den Keywords"},
          {"Esc", "Abbrechen"},
          {"Strg+C / Strg+V", "Kopieren / Einfügen (auf alle ausgewählten ersten Seiten)"},
          {"Entf", "Zelle leeren; in der Seiten-Spalte: Löschen (wie X)"}}},
        {"Ansicht und Drehen",
         {{"R / Umschalt+R", "Rechts / links drehen"},
          {"D", "Vorgeschlagene Drehung übernehmen"},
          {"Strg+D", "Alle Drehvorschläge übernehmen"},
          {"Strg++ / Strg+− / Strg+0", "Zoom / ganze Seite"},
          {"Strg+Umschalt+Pfeile", "Ausschnitt verschieben"}}},
        {"Allgemein",
         {{"Strg+O", "Stapel laden"},
          {"Strg+Alt+O", "Stapel unten anfügen (oder PDFs ins Fenster ziehen)"},
          {"Strg+Umschalt+O", "Beschreibung laden"},
          {"Strg+S", "Speichern"},
          {"Strg+W", "Projekt schließen"},
          {"Strg+E", "Extrahieren"},
          {"Strg+Z / Strg+Y", "Rückgängig / Wiederholen"},
          {"Strg+1 / Strg+2", "Aufteilen / Upload"},
          {"Strg+L / Strg+Umschalt+L", "Letzten Durchlauf / Verzeichnis für den Upload"},
          {"Strg+Enter", "Hochladen (im Upload)"},
          {"Strg+Umschalt+Entf", "Upload zurücknehmen"},
          {"Strg+,", "Einstellungen"},
          {"F1", "Diese Übersicht"}}},
    };

    auto *dlg = new QDialog;
    dlg->setWindowTitle(QStringLiteral("Tastenkürzel"));
    auto *main = new QVBoxLayout(dlg);
    auto *tree = new QTreeWidget;
    tree->setColumnCount(2);
    tree->setHeaderLabels({QStringLiteral("Taste"), QStringLiteral("Funktion")});
    tree->setRootIsDecorated(false);
    tree->setItemsExpandable(false);
    tree->setAlternatingRowColors(true);
    tree->setSelectionMode(QAbstractItemView::NoSelection);
    tree->setWordWrap(true);
    for (const Group &g : groups) {
        auto *top = new QTreeWidgetItem(tree, {QString::fromUtf8(g.title)});
        top->setFirstColumnSpanned(true);
        top->setFont(0, boldFont(tree->font()));
        for (const Entry &e : g.entries)
            new QTreeWidgetItem(top, {QString::fromUtf8(e.keys), QString::fromUtf8(e.what)});
    }
    tree->expandAll();
    tree->resizeColumnToContents(0);
    tree->setColumnWidth(0, tree->columnWidth(0) + 16);
    main->addWidget(tree);

    auto *buttons = new QDialogButtonBox(QDialogButtonBox::Close);
    setButtonText(buttons, QDialogButtonBox::Close, QStringLiteral("Schließen"));
    connect(buttons, &QDialogButtonBox::rejected, dlg, &QDialog::reject);
    main->addWidget(buttons);

    prepare(dlg);
    dlg->resize(720, 600);
    dlg->open();
}

// ------------------------------------------------------------ export preview

void NativeDialogs::exportPreview(const QString &json, const QJSValue &confirmed, const QJSValue &showRow)
{
    const QJsonObject plan = parseObject(json);
    const QJsonArray docs = plan.value(QStringLiteral("documents")).toArray();
    const int deleted = plan.value(QStringLiteral("deleted")).toInt();
    const int duplicates = plan.value(QStringLiteral("duplicates")).toInt();

    auto *dlg = new QDialog;
    dlg->setWindowTitle(QStringLiteral("Vorschau: Extrahieren"));
    auto *main = new QVBoxLayout(dlg);

    QString summary = QStringLiteral("%1 Dokumente mit %2 Seiten werden geschrieben")
                          .arg(docs.size())
                          .arg(plan.value(QStringLiteral("exported")).toInt());
    if (deleted > 0)
        summary += QStringLiteral(", %1 gelöschte Seiten kommen in „geloeschte-seiten.pdf“").arg(deleted);
    summary += QStringLiteral(" (%1 Seiten insgesamt).").arg(plan.value(QStringLiteral("pages")).toInt());
    auto *intro = new QLabel(summary);
    intro->setWordWrap(true);
    main->addWidget(intro);
    if (duplicates > 0)
        main->addWidget(noteRow(QStyle::SP_MessageBoxWarning,
                                QStringLiteral("%1 Dateiname(n) gibt es mehrfach; sie bekommen _v2, _v3 …").arg(duplicates)));
    if (plan.value(QStringLiteral("reordered")).toBool())
        main->addWidget(noteRow(QStyle::SP_MessageBoxInformation,
                                QStringLiteral("Seiten wurden verschoben. Der Stempel nennt weiter die Nummer im Papierstapel.")));

    auto *tree = new QTreeWidget;
    tree->setHeaderLabels({QStringLiteral("Nr."), QStringLiteral("Datei"), QStringLiteral("Seiten"), QStringLiteral("Seitennummern")});
    tree->setRootIsDecorated(false);
    tree->setAlternatingRowColors(true);
    tree->setUniformRowHeights(true);
    tree->setAllColumnsShowFocus(true);
    for (const QJsonValue &v : docs) {
        const QJsonObject d = v.toObject();
        auto *it = new QTreeWidgetItem(tree, {QString::number(d.value(QStringLiteral("no")).toInt()),
                                              d.value(QStringLiteral("file")).toString(),
                                              QString::number(d.value(QStringLiteral("pages")).toInt()),
                                              d.value(QStringLiteral("numbers")).toString()});
        it->setTextAlignment(0, Qt::AlignRight | Qt::AlignVCenter);
        it->setTextAlignment(2, Qt::AlignRight | Qt::AlignVCenter);
        const QString tip = d.value(QStringLiteral("date")).toString() + QStringLiteral(" · ")
                            + d.value(QStringLiteral("keywords")).toString()
                            + QStringLiteral("\nDoppelklick zeigt die erste Seite");
        for (int c = 0; c < 4; ++c)
            it->setToolTip(c, tip);
        it->setData(0, Qt::UserRole, d.value(QStringLiteral("firstRow")).toInt());
    }
    tree->header()->setSectionResizeMode(1, QHeaderView::Stretch);
    tree->header()->setStretchLastSection(false);
    tree->resizeColumnToContents(0);
    tree->resizeColumnToContents(2);
    tree->setColumnWidth(3, 200);
    main->addWidget(tree, 1);
    connect(tree, &QTreeWidget::itemActivated, dlg, [this, dlg, showRow](QTreeWidgetItem *it) {
        const int row = it->data(0, Qt::UserRole).toInt();
        dlg->reject();
        call(showRow, {row});
    });

    auto *buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel);
    QPushButton *start = setButtonText(buttons, QDialogButtonBox::Ok, QStringLiteral("Extrahieren"));
    start->setIcon(QIcon::fromTheme(QStringLiteral("document-export")));
    setButtonText(buttons, QDialogButtonBox::Cancel, QStringLiteral("Abbrechen"));
    connect(buttons, &QDialogButtonBox::rejected, dlg, &QDialog::reject);
    connect(buttons, &QDialogButtonBox::accepted, dlg, &QDialog::accept);
    main->addWidget(buttons);
    connect(dlg, &QDialog::accepted, this, [this, confirmed] { call(confirmed); });

    prepare(dlg);
    dlg->resize(900, 620);
    dlg->open();
    start->setFocus();
}

// ------------------------------------------------------------ revert upload

void NativeDialogs::revertUpload(const QJSValue &load, const QJSValue &revert)
{
    auto *dlg = new QDialog;
    m_revert = dlg;
    dlg->setWindowTitle(QStringLiteral("Upload zurücknehmen"));
    auto *main = new QVBoxLayout(dlg);
    auto *intro = new QLabel(QStringLiteral("Jeder Upload hat in Paperless ein eigenes Tag. Alle Dokumente mit diesem "
                                            "Tag werden gelöscht, danach das Tag selbst."));
    intro->setWordWrap(true);
    main->addWidget(intro);

    auto *tree = new QTreeWidget;
    tree->setObjectName(QStringLiteral("tags"));
    tree->setHeaderLabels({QStringLiteral("Upload"), QStringLiteral("Dokumente")});
    tree->setRootIsDecorated(false);
    tree->setAllColumnsShowFocus(true);
    tree->setUniformRowHeights(true);
    tree->header()->setSectionResizeMode(0, QHeaderView::Stretch);
    tree->header()->setStretchLastSection(false);
    tree->setEnabled(false);
    main->addWidget(tree, 1);
    auto *status = new QLabel(QStringLiteral("Uploads werden aus Paperless geladen …"));
    status->setObjectName(QStringLiteral("status"));
    main->addWidget(status);

    auto *buttons = new QDialogButtonBox;
    QPushButton *del = buttons->addButton(QStringLiteral("&Löschen …"), QDialogButtonBox::DestructiveRole);
    del->setIcon(QIcon::fromTheme(QStringLiteral("edit-delete")));
    del->setEnabled(false);
    del->setObjectName(QStringLiteral("delete"));
    QPushButton *cancel = buttons->addButton(QDialogButtonBox::Cancel);
    cancel->setText(QStringLiteral("Abbrechen"));
    connect(buttons, &QDialogButtonBox::rejected, dlg, &QDialog::reject);
    main->addWidget(buttons);

    auto selectedOk = [tree] {
        QTreeWidgetItem *it = tree->currentItem();
        return it && it->data(1, Qt::UserRole).toInt() >= 0;
    };
    connect(tree, &QTreeWidget::currentItemChanged, del, [del, selectedOk] { del->setEnabled(selectedOk()); });
    auto ask = [this, dlg, tree, selectedOk, revert] {
        if (!selectedOk())
            return;
        QTreeWidgetItem *it = tree->currentItem();
        const int id = it->data(0, Qt::UserRole).toInt();
        const QString name = it->text(0);
        const int count = it->data(1, Qt::UserRole).toInt();
        QMessageBox box(QMessageBox::Warning, QStringLiteral("Upload zurücknehmen"),
                        QStringLiteral("%1 Dokumente mit dem Tag „%2“ werden in Paperless gelöscht.").arg(count).arg(name),
                        QMessageBox::NoButton, dlg);
        box.setInformativeText(QStringLiteral("Das lässt sich nicht rückgängig machen."));
        QPushButton *yes = box.addButton(QStringLiteral("Endgültig löschen"), QMessageBox::DestructiveRole);
        yes->setIcon(QIcon::fromTheme(QStringLiteral("edit-delete")));
        QPushButton *no = box.addButton(QStringLiteral("Abbrechen"), QMessageBox::RejectRole);
        box.setDefaultButton(no);
        box.setEscapeButton(no);
        box.exec();
        if (box.clickedButton() != yes)
            return;
        call(revert, {id, name});
        dlg->accept();
    };
    connect(del, &QPushButton::clicked, dlg, ask);
    connect(tree, &QTreeWidget::itemActivated, dlg, ask);

    prepare(dlg);
    dlg->resize(560, 380);
    dlg->open();
    call(load);
}

void NativeDialogs::uploadTags(const QString &json)
{
    if (!m_revert)
        return;
    auto *tree = m_revert->findChild<QTreeWidget *>(QStringLiteral("tags"));
    auto *status = m_revert->findChild<QLabel *>(QStringLiteral("status"));
    if (!tree || !status)
        return;
    tree->clear();
    const QJsonArray tags = QJsonDocument::fromJson(json.toUtf8()).array();
    const QFont mono = QFontDatabase::systemFont(QFontDatabase::FixedFont);
    for (const QJsonValue &v : tags) {
        const QJsonObject t = v.toObject();
        const int count = t.value(QStringLiteral("count")).toInt(-1);
        auto *it = new QTreeWidgetItem(tree, {t.value(QStringLiteral("name")).toString(),
                                              count >= 0 ? QString::number(count) : QStringLiteral("?")});
        it->setFont(0, mono);
        it->setTextAlignment(1, Qt::AlignRight | Qt::AlignVCenter);
        it->setData(0, Qt::UserRole, t.value(QStringLiteral("id")).toInt());
        it->setData(1, Qt::UserRole, count);
    }
    tree->resizeColumnToContents(1);
    tree->setEnabled(!tags.isEmpty());
    status->setVisible(tags.isEmpty());
    status->setText(QStringLiteral("Keine Sortex-Uploads in Paperless gefunden."));
    if (!tags.isEmpty()) {
        tree->setCurrentItem(tree->topLevelItem(0));
        tree->setFocus();
    }
}

// ------------------------------------------------------------ palette

void NativeDialogs::setPalette(const QVariantMap &colors)
{
    if (colors.isEmpty()) {
        if (m_paletteForced) {
            QApplication::setPalette(m_systemPalette);
            m_paletteForced = false;
        }
        return;
    }
    if (!m_paletteForced) {
        m_systemPalette = QApplication::palette();
        m_paletteForced = true;
    }
    static const QList<QPair<const char *, QPalette::ColorRole>> roles{
        {"window", QPalette::Window},         {"windowText", QPalette::WindowText},
        {"base", QPalette::Base},             {"alternateBase", QPalette::AlternateBase},
        {"text", QPalette::Text},             {"button", QPalette::Button},
        {"buttonText", QPalette::ButtonText}, {"highlight", QPalette::Highlight},
        {"highlightedText", QPalette::HighlightedText}, {"placeholderText", QPalette::PlaceholderText},
        {"toolTipBase", QPalette::ToolTipBase}, {"toolTipText", QPalette::ToolTipText},
        {"mid", QPalette::Mid},
    };
    QPalette p = m_systemPalette;
    for (const auto &[key, role] : roles) {
        const QVariant v = colors.value(QLatin1String(key));
        if (v.isValid())
            p.setColor(role, v.value<QColor>());
    }
    // inactive text of a forced scheme, e.g. the hints below fields
    p.setColor(QPalette::Disabled, QPalette::WindowText, colors.value(QStringLiteral("placeholderText")).value<QColor>());
    p.setColor(QPalette::Disabled, QPalette::Text, colors.value(QStringLiteral("placeholderText")).value<QColor>());
    QApplication::setPalette(p);
}
