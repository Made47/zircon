// Start aplikacji: QApplication (Qt Widgets jest potrzebny dla ikony w zasobniku i jej menu),
// silnik QML, ikona w zasobniku i pilnowanie jednej kopii programu (QLocalServer).
//
// Logika (DPI, tłumaczenia) zostaje w QML/Ruście - menu zasobnika pyta okno o dane
// funkcją trayMenu() i wywołuje showWindow() / applyDpiLevel(index).

#include <QAction>
#include <QApplication>
#include <QColor>
#include <QIcon>
#include <QPen>
#include <QLocalServer>
#include <QLocalSocket>
#include <QMenu>
#include <QPainter>
#include <QPixmap>
#include <QQmlApplicationEngine>
#include <QSystemTrayIcon>
#include <QUrl>
#include <QVariant>
#include <QVariantMap>

#include "trayhelper.h"

namespace {

QString serverName()
{
    QString user = qEnvironmentVariable("USER");
    if (user.isEmpty())
        user = qEnvironmentVariable("USERNAME");
    return QStringLiteral("zircon-gui-") + user;
}

QObject *rootObject(QQmlApplicationEngine &engine)
{
    const auto roots = engine.rootObjects();
    return roots.isEmpty() ? nullptr : roots.first();
}

QVariant callRoot(QQmlApplicationEngine &engine, const char *method, const QVariant &arg = QVariant())
{
    QObject *root = rootObject(engine);
    if (!root)
        return {};
    QVariant ret;
    if (arg.isValid())
        QMetaObject::invokeMethod(root, method, Q_RETURN_ARG(QVariant, ret), Q_ARG(QVariant, arg));
    else
        QMetaObject::invokeMethod(root, method, Q_RETURN_ARG(QVariant, ret));
    return ret;
}

} // namespace

extern "C" int zircon_gui_run(int start_hidden)
{
    static int argc = 1;
    static char name[] = "zircon-gui";
    static char *argv[] = {name, nullptr};
    QApplication app(argc, argv);
    QApplication::setApplicationName(QStringLiteral("zircon-gui"));
    QApplication::setOrganizationName(QStringLiteral("zircon"));
    // ikona okna: jasny korpus z ciemnym konturem - czytelna na każdym tle
    QApplication::setWindowIcon(makeMouseIcon(QColor(0x23, 0x26, 0x29), QColor(0x02, 0xa5, 0xfd), QColor(0xf4, 0xf4, 0xf6)));
    // okno może się ukryć w zasobniku - zamknięcie ostatniego okna nie kończy programu
    QApplication::setQuitOnLastWindowClosed(false);

    // Jedna kopia programu: druga tylko prosi pierwszą o pokazanie okna.
    {
        QLocalSocket probe;
        probe.connectToServer(serverName());
        if (probe.waitForConnected(300)) {
            probe.write("show\n");
            probe.waitForBytesWritten(300);
            probe.disconnectFromServer();
            return 0;
        }
    }
    QLocalServer::removeServer(serverName());
    QLocalServer server;
    server.setSocketOptions(QLocalServer::UserAccessOption);
    server.listen(serverName());

    const bool trayAvailable = QSystemTrayIcon::isSystemTrayAvailable();

    QQmlApplicationEngine engine;
    engine.setInitialProperties({
        {QStringLiteral("startHidden"), bool(start_hidden) && trayAvailable},
        {QStringLiteral("trayAvailable"), trayAvailable},
    });
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreationFailed, &app,
                     []() { QCoreApplication::exit(1); }, Qt::QueuedConnection);
    engine.load(QUrl(QStringLiteral("qrc:/qt/qml/pl/zircon/qml/Main.qml")));
    if (engine.rootObjects().isEmpty())
        return 1;

    QObject::connect(&server, &QLocalServer::newConnection, &app, [&]() {
        while (QLocalSocket *s = server.nextPendingConnection()) {
            QObject::connect(s, &QLocalSocket::disconnected, s, &QObject::deleteLater);
            callRoot(engine, "showWindow");
        }
    });

    QSystemTrayIcon tray;
    QMenu menu;
    if (trayAvailable) {
        tray.setIcon(QApplication::windowIcon());
        tray.setToolTip(QStringLiteral("Zircon XIII"));
        tray.setContextMenu(&menu);

        auto rebuild = [&]() {
            menu.clear();
            const QVariantMap m = callRoot(engine, "trayMenu").toMap();
            tray.setToolTip(m.value(QStringLiteral("tooltip"), QStringLiteral("Zircon XIII")).toString());
            QObject::connect(menu.addAction(m.value(QStringLiteral("show")).toString()), &QAction::triggered, &app,
                             [&]() { callRoot(engine, "showWindow"); });
            menu.addSeparator();
            const QVariantList levels = m.value(QStringLiteral("levels")).toList();
            if (!levels.isEmpty()) {
                menu.addSection(m.value(QStringLiteral("levelsTitle")).toString());
                for (const QVariant &v : levels) {
                    const QVariantMap l = v.toMap();
                    const int idx = l.value(QStringLiteral("index")).toInt();
                    QAction *a = menu.addAction(l.value(QStringLiteral("label")).toString());
                    a->setCheckable(true);
                    a->setChecked(l.value(QStringLiteral("active")).toBool());
                    QObject::connect(a, &QAction::triggered, &app, [&engine, idx]() {
                        callRoot(engine, "applyDpiLevel", idx);
                    });
                }
            }
            menu.addSeparator();
            QObject::connect(menu.addAction(m.value(QStringLiteral("quit")).toString()), &QAction::triggered, &app,
                             &QCoreApplication::quit);
        };
        rebuild();
        QObject::connect(&menu, &QMenu::aboutToShow, &app, rebuild);
        QObject::connect(&tray, &QSystemTrayIcon::activated, &app, [&](QSystemTrayIcon::ActivationReason r) {
            if (r == QSystemTrayIcon::Trigger || r == QSystemTrayIcon::DoubleClick)
                callRoot(engine, "toggleWindow");
        });
        // ustawienie „Ikona w zasobniku” i komunikaty z okna QML
        if (QObject *root = rootObject(engine)) {
            auto *helper = new TrayHelper(&tray, root, &app);
            QObject::connect(root, SIGNAL(trayEnabledChanged()), helper, SLOT(sync()));
            QObject::connect(root, SIGNAL(trayColorChanged()), helper, SLOT(updateIcon()));
            helper->updateIcon();
            QObject::connect(root, SIGNAL(trayMessage(QString,QString)), helper, SLOT(message(QString,QString)));
            helper->sync();
        }
    }

    // Bez ikony w zasobniku zamknięcie okna kończy program.
    if (!trayAvailable)
        QApplication::setQuitOnLastWindowClosed(true);

    return app.exec();
}
