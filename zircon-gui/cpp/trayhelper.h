// Pomocnik zasobnika: reaguje na sygnały okna QML (ustawienie „Ikona w zasobniku”, komunikaty,
// kolor aktywnego poziomu DPI) i rysuje ikonę.
#pragma once

#include <QApplication>
#include <QColor>
#include <QEvent>
#include <QIcon>
#include <QObject>
#include <QPainter>
#include <QPainterPath>
#include <QPalette>
#include <QPen>
#include <QPixmap>
#include <QPointer>
#include <QQmlProperty>
#include <QSystemTrayIcon>

// Ikona „B”: kontur myszy w kolorze tekstu panelu i kropka w kolorze aktywnego poziomu DPI.
// fill – wypełnienie korpusu (przezroczyste w zasobniku, jasne w ikonie okna);
// dot – niepoprawny kolor = brak kropki (mysz niepołączona).
inline QIcon makeMouseIcon(const QColor &outline, const QColor &dot, const QColor &fill = Qt::transparent)
{
    QIcon icon;
    for (int size : {16, 22, 24, 32, 48, 64, 128, 256}) {
        QPixmap pm(size, size);
        pm.fill(Qt::transparent);
        QPainter p(&pm);
        p.setRenderHint(QPainter::Antialiasing);
        const qreal s = size;
        const qreal lw = qMax<qreal>(1.2, s * 0.08);
        const QRectF body(s * 0.25 + lw / 2, s * 0.06 + lw / 2, s * 0.5 - lw, s * 0.88 - lw);
        const qreal r = body.width() / 2;
        QPainterPath path;
        path.addRoundedRect(body, r, r);
        p.fillPath(path, fill);
        QPen pen(outline, lw);
        pen.setCapStyle(Qt::RoundCap);
        p.setPen(pen);
        p.drawPath(path);
        p.drawLine(QPointF(s * 0.5, s * 0.08), QPointF(s * 0.5, s * 0.36));
        if (dot.isValid()) {
            p.setPen(Qt::NoPen);
            p.setBrush(dot);
            p.drawEllipse(QPointF(s * 0.5, s * 0.64), s * 0.11, s * 0.11);
        }
        p.end();
        icon.addPixmap(pm);
    }
    return icon;
}

class TrayHelper : public QObject
{
    Q_OBJECT
public:
    TrayHelper(QSystemTrayIcon *tray, QObject *root, QObject *parent = nullptr)
        : QObject(parent), m_tray(tray), m_root(root)
    {
        // zmiana motywu (jasny/ciemny) - kolor konturu idzie za kolorem tekstu
        qApp->installEventFilter(this);
    }

public Q_SLOTS:
    void sync()
    {
        if (m_root)
            m_tray->setVisible(QQmlProperty::read(m_root, QStringLiteral("trayEnabled")).toBool());
    }

    void message(const QString &title, const QString &text)
    {
        if (m_tray->isVisible())
            m_tray->showMessage(title, text, QApplication::windowIcon(), 6000);
    }

    // kolor kropki z właściwości trayColor okna („#rrggbb”, pusty = mysz niepołączona)
    void updateIcon()
    {
        const QString c = m_root ? QQmlProperty::read(m_root, QStringLiteral("trayColor")).toString() : QString();
        const QColor outline = QApplication::palette().color(QPalette::WindowText);
        m_tray->setIcon(makeMouseIcon(outline, c.isEmpty() ? QColor() : QColor(c)));
    }

protected:
    bool eventFilter(QObject *obj, QEvent *e) override
    {
        if (obj == qApp && e->type() == QEvent::ApplicationPaletteChange)
            updateIcon();
        return QObject::eventFilter(obj, e);
    }

private:
    QSystemTrayIcon *m_tray;
    QPointer<QObject> m_root;
};
