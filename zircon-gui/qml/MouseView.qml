import QtQuick
import QtQuick.Controls

// Widok myszy z góry z numerami przycisków 1–6 (jak w programie Genesis; 7. nie jest zaznaczony na rysunku).
Item {
    id: mv
    property int selected: -1   // przycisk 1..7
    signal picked(int button)
    implicitWidth: 260
    implicitHeight: 380

    readonly property real s: Math.min(width / 260, height / 380)

    Canvas {
        id: cv
        anchors.centerIn: parent
        width: 200 * mv.s
        height: 340 * mv.s
        onPaint: {
            const c = getContext("2d")
            const w = width, h = height
            c.reset()
            c.fillStyle = "#26262b"
            c.strokeStyle = "#44444c"
            c.lineWidth = 2
            c.beginPath()
            c.moveTo(w * 0.5, h * 0.02)
            c.bezierCurveTo(w * 0.05, h * 0.02, w * 0.02, h * 0.25, w * 0.08, h * 0.55)
            c.bezierCurveTo(w * 0.12, h * 0.85, w * 0.25, h * 0.98, w * 0.5, h * 0.98)
            c.bezierCurveTo(w * 0.75, h * 0.98, w * 0.88, h * 0.85, w * 0.92, h * 0.55)
            c.bezierCurveTo(w * 0.98, h * 0.25, w * 0.95, h * 0.02, w * 0.5, h * 0.02)
            c.fill(); c.stroke()
            // podział lewy/prawy i linia przycisków
            c.beginPath(); c.moveTo(w * 0.5, h * 0.03); c.lineTo(w * 0.5, h * 0.40); c.stroke()
            c.beginPath(); c.moveTo(w * 0.07, h * 0.42); c.quadraticCurveTo(w * 0.5, h * 0.40, w * 0.93, h * 0.42); c.stroke()
            // kółko
            c.fillStyle = "#e05050"
            c.fillRect(w * 0.455, h * 0.10, w * 0.09, h * 0.14)
            // przycisk DPI
            c.fillStyle = "#38383f"
            c.fillRect(w * 0.47, h * 0.28, w * 0.06, h * 0.07)
            // logo
            c.strokeStyle = "#6a6a74"
            c.beginPath(); c.arc(w * 0.5, h * 0.80, w * 0.06, 0, Math.PI * 2); c.stroke()
        }
    }

    // pozycje znaczników (względem płótna)
    readonly property var marks: [
        { n: 1, x: 0.22, y: 0.20 },
        { n: 2, x: 0.78, y: 0.20 },
        { n: 3, x: 0.50, y: 0.03 },
        { n: 4, x: -0.06, y: 0.40 },
        { n: 5, x: -0.06, y: 0.55 },
        { n: 6, x: 0.50, y: 0.33 }
    ]
    Repeater {
        model: mv.marks
        Rectangle {
            required property var modelData
            width: 26 * Math.max(0.8, mv.s); height: width; radius: 4
            x: cv.x + modelData.x * cv.width - width / 2
            y: cv.y + modelData.y * cv.height + (modelData.n === 3 ? 18 : 0) - height / 2 + (modelData.n === 6 ? 14 : 0)
            color: mv.selected === modelData.n ? palette.highlight : "#8a8a94"
            Label {
                anchors.centerIn: parent
                text: modelData.n
                color: "white"
                font.bold: true
            }
            MouseArea {
                anchors.fill: parent
                cursorShape: Qt.PointingHandCursor
                onClicked: mv.picked(modelData.n)
            }
        }
    }
}
