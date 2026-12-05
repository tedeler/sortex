// Small Qt calls that cxx-qt-lib does not expose.
#include <QtGui/QGuiApplication>
#include <QtGui/QIcon>

extern "C" void sortex_platform_setup()
{
    QGuiApplication::setDesktopFileName(QStringLiteral("de.sortex.app"));
    QIcon icon = QIcon::fromTheme(QStringLiteral("de.sortex.app"),
                                  QIcon(QStringLiteral(":/qt/qml/de/sortex/app/assets/sortex.svg")));
    QGuiApplication::setWindowIcon(icon);
}
