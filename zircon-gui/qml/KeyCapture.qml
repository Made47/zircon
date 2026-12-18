import QtQuick
import QtQuick.Controls
import pl.zircon

// Pole „naciśnij skrót”: po kliknięciu łapie kombinację klawiszy (np. Ctrl+Shift+A).
Rectangle {
    id: kc
    function t(s) { return Zircon.tr(s, Zircon.language + Zircon.revision) }
    property string combo: ""
    signal captured(string combo)

    implicitWidth: 220
    implicitHeight: 32
    radius: 4
    color: activeFocus ? Qt.rgba(palette.highlight.r, palette.highlight.g, palette.highlight.b, 0.18) : palette.base
    border.color: activeFocus ? palette.highlight : palette.mid
    border.width: activeFocus ? 2 : 1
    activeFocusOnTab: true

    Label {
        anchors.centerIn: parent
        width: parent.width - 12
        horizontalAlignment: Text.AlignHCenter
        elide: Text.ElideRight
        text: kc.activeFocus ? t("Naciśnij skrót…") : (kc.combo.length ? kc.combo : t("Kliknij i naciśnij skrót"))
        opacity: kc.combo.length || kc.activeFocus ? 1 : 0.6
    }
    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        onClicked: kc.forceActiveFocus()
    }
    Keys.onPressed: (e) => {
        // same modyfikatory czekają na właściwy klawisz
        if ([Qt.Key_Shift, Qt.Key_Control, Qt.Key_Alt, Qt.Key_Meta, Qt.Key_AltGr, Qt.Key_Super_L, Qt.Key_Super_R].indexOf(e.key) >= 0) {
            e.accepted = true
            return
        }
        const s = Zircon.qt_key_combo(e.key, e.modifiers)
        e.accepted = true
        if (s.length) {
            kc.combo = s
            kc.captured(s)
            kc.focus = false
        }
    }
}
