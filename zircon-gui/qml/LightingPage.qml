import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs
import QtQuick.Layouts
import pl.zircon

// Podświetlenie: tryb, kolor, jasność, szybkość.
Item {
    id: page
    function t(s) { return Zircon.tr(s, Zircon.language + Zircon.revision) }
    function hex(c) { return "#" + c.map(v => ("0" + v.toString(16)).slice(-2)).join("") }
    function rgb(col) { return [Math.round(col.r * 255), Math.round(col.g * 255), Math.round(col.b * 255)] }

    readonly property var led: win.cfg.led || { mode: "static", color: [255, 255, 255], brightness: 10, speed: 5 }
    readonly property var modes: ["static", "breathing", "prism", "neon", "streak", "color_breathing", "off"]
    // teksty tłumaczone przy wyświetlaniu – model ComboBox nie może się zmieniać przy zmianie języka
    readonly property var modeNames: ["Stały", "Oddychający", "Prismo", "Neon", "Smuga", "Kolorowy oddech", "Wyłączone"]
    readonly property bool hasColor: ["prism", "off"].indexOf(led.mode) < 0
    readonly property bool hasSpeed: ["static", "off"].indexOf(led.mode) < 0
    readonly property var presets: [
        [255, 0, 0], [0, 255, 255], [0, 255, 0], [255, 0, 255], [255, 255, 0], [255, 96, 0], [0, 0, 255],
        [230, 0, 126], [40, 160, 230], [110, 30, 140], [255, 255, 255], [140, 180, 40], [255, 160, 60], [220, 110, 170]
    ]

    function setLed(fn) {
        win.edit(c => {
            if (!c.led) c.led = JSON.parse(JSON.stringify(page.led))
            fn(c.led)
        })
    }

    RowLayout {
        anchors.fill: parent
        spacing: 30

        ColumnLayout {
            Layout.alignment: Qt.AlignTop
            Layout.preferredWidth: 440
            spacing: 14

            Label { text: t("Podświetlenie"); font.pixelSize: 18; font.bold: true }

            RowLayout {
                spacing: 12
                Label { text: t("Tryb"); Layout.preferredWidth: 80 }
                ComboBox {
                    id: modeBox
                    Layout.preferredWidth: 240
                    model: page.modeNames
                    currentIndex: page.modes.indexOf(page.led.mode)
                    displayText: page.t(page.modeNames[Math.max(0, currentIndex)])
                    delegate: ItemDelegate {
                        required property var modelData
                        required property int index
                        width: ListView.view ? ListView.view.width : 0
                        text: page.t(modelData)
                        highlighted: modeBox.highlightedIndex === index
                    }
                    onActivated: (i) => page.setLed(l => l.mode = page.modes[i])
                }
            }

            ColumnLayout {
                enabled: page.hasColor
                opacity: enabled ? 1 : 0.4
                spacing: 10
                RowLayout {
                    spacing: 12
                    Label { text: t("Kolor"); Layout.preferredWidth: 80 }
                    ColorSwatch {
                        width: 40; height: 40
                        color: page.hex(page.led.color)
                        onClicked: { colorDlg.selectedColor = color; colorDlg.open() }
                    }
                    TextField {
                        Layout.preferredWidth: 100
                        text: page.hex(page.led.color)
                        validator: RegularExpressionValidator { regularExpression: /#?[0-9a-fA-F]{6}/ }
                        onEditingFinished: {
                            const h = text.replace("#", "")
                            const v = [0, 2, 4].map(i => parseInt(h.substr(i, 2), 16))
                            if (v.every(x => !isNaN(x))) page.setLed(l => l.color = v)
                        }
                    }
                    Button {
                        text: t("Wybierz…")
                        onClicked: { colorDlg.selectedColor = page.hex(page.led.color); colorDlg.open() }
                    }
                }
                Label { text: t("Kolory gotowe"); opacity: 0.7 }
                Grid {
                    columns: 7
                    spacing: 8
                    Repeater {
                        model: page.presets
                        ColorSwatch {
                            required property var modelData
                            width: 30; height: 30
                            color: page.hex(modelData)
                            selected: JSON.stringify(modelData) === JSON.stringify(page.led.color)
                            onClicked: page.setLed(l => l.color = modelData)
                        }
                    }
                }
            }

            RowLayout {
                spacing: 12
                enabled: page.led.mode !== "off"
                opacity: enabled ? 1 : 0.4
                Label { text: t("Jasność"); Layout.preferredWidth: 80 }
                Slider {
                    id: bri
                    Layout.preferredWidth: 260
                    from: 1; to: 10; stepSize: 1
                    snapMode: Slider.SnapAlways
                    value: page.led.brightness
                    onPressedChanged: if (!pressed && value !== page.led.brightness) page.setLed(l => l.brightness = value)
                }
                Label { text: bri.value }
            }
            RowLayout {
                spacing: 12
                enabled: page.hasSpeed
                opacity: enabled ? 1 : 0.4
                Label { text: t("Szybkość"); Layout.preferredWidth: 80 }
                Slider {
                    id: spd
                    Layout.preferredWidth: 260
                    from: 1; to: 10; stepSize: 1
                    snapMode: Slider.SnapAlways
                    value: page.led.speed
                    onPressedChanged: if (!pressed && value !== page.led.speed) page.setLed(l => l.speed = value)
                }
                Label { text: spd.value }
            }

            CheckBox {
                text: t("Wyłączaj podświetlenie podczas ruchu myszą")
                checked: win.cfg.led_off_moving
                onClicked: win.edit(c => c.led_off_moving = checked)
            }
        }

        // podgląd koloru
        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Rectangle {
                id: glow
                anchors.centerIn: parent
                width: Math.min(parent.width, parent.height) * 0.55
                height: width
                radius: width / 2
                color: page.led.mode === "off" ? "#202024" : page.hex(page.led.color)
                opacity: page.led.mode === "off" ? 1 : 0.25 + 0.075 * page.led.brightness
                gradient: page.led.mode === "prism" ? rainbow : null
                Gradient {
                    id: rainbow
                    orientation: Gradient.Horizontal
                    GradientStop { position: 0.0; color: "#ff0040" }
                    GradientStop { position: 0.33; color: "#40ff40" }
                    GradientStop { position: 0.66; color: "#4060ff" }
                    GradientStop { position: 1.0; color: "#ff00ff" }
                }
                SequentialAnimation on scale {
                    running: ["breathing", "color_breathing", "neon"].indexOf(page.led.mode) >= 0
                    loops: Animation.Infinite
                    alwaysRunToEnd: true
                    NumberAnimation { to: 0.85; duration: 2200 - 180 * page.led.speed; easing.type: Easing.InOutSine }
                    NumberAnimation { to: 1.0; duration: 2200 - 180 * page.led.speed; easing.type: Easing.InOutSine }
                }
            }
            Label {
                anchors.top: glow.bottom
                anchors.topMargin: 12
                anchors.horizontalCenter: parent.horizontalCenter
                text: t("Podgląd (przybliżony)")
                opacity: 0.6
            }
        }
    }

    ColorDialog {
        id: colorDlg
        title: t("Kolor podświetlenia")
        onAccepted: { const v = page.rgb(selectedColor); page.setLed(l => l.color = v) }
    }
}
