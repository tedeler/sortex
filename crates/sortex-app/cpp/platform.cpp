// Small Qt calls that cxx-qt-lib does not expose.
#include <QtGui/QGuiApplication>
#include <QtGui/QIcon>
#include <QtCore/QLibraryInfo>
#include <QtCore/QLocale>
#include <QtCore/QTranslator>
#include <QtWidgets/QApplication>

// A QApplication (not just QGuiApplication) makes Sortex a regular desktop app:
// KDE's platform theme only offers its native file dialog to widget applications
// and only then picks the Breeze controls style (org.kde.desktop). Elsewhere Qt
// uses Fusion with the system palette. QT_QUICK_CONTROLS_STYLE still wins.
extern "C" QApplication *sortex_app_new(int *argc, char **argv, const char *version)
{
    auto *app = new QApplication(*argc, argv);
    QCoreApplication::setApplicationName(QStringLiteral("Sortex"));
    QCoreApplication::setOrganizationName(QStringLiteral("sortex"));
    QCoreApplication::setOrganizationDomain(QStringLiteral("sortex.de"));
    QCoreApplication::setApplicationVersion(QString::fromUtf8(version));
    // Qt's own texts (file dialog, context menus of text fields) in the system language
    auto *qtTranslator = new QTranslator(app);
    if (qtTranslator->load(QLocale(), QStringLiteral("qtbase"), QStringLiteral("_"),
                           QLibraryInfo::path(QLibraryInfo::TranslationsPath)))
        QCoreApplication::installTranslator(qtTranslator);
    return app;
}

extern "C" int sortex_app_exec()
{
    return QApplication::exec();
}

extern "C" void sortex_app_delete(QApplication *app)
{
    delete app;
}

extern "C" void sortex_platform_setup()
{
    QGuiApplication::setDesktopFileName(QStringLiteral("de.sortex.app"));
    QIcon icon = QIcon::fromTheme(QStringLiteral("de.sortex.app"),
                                  QIcon(QStringLiteral(":/qt/qml/de/sortex/app/assets/sortex.svg")));
    QGuiApplication::setWindowIcon(icon);
}
