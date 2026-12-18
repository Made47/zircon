import QtQuick

// Kwadrat koloru; kliknięcie = clicked().
Rectangle {
    id: sw
    property bool selected: false
    signal clicked()
    width: 26
    height: 26
    radius: 4
    border.width: selected ? 3 : 1
    border.color: selected ? palette.highlight : Qt.rgba(0.5, 0.5, 0.5, 0.8)
    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        onClicked: sw.clicked()
    }
}
