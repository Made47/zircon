import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs
import QtQuick.Layouts
import pl.zircon

// DPI, polling, LOD i ustawienia sensora.
ScrollView {
    id: page
    function t(s) { return Zircon.tr(s, Zircon.language + Zircon.revision) }
    function hex(c) { return "#" + c.map(v => ("0" + v.toString(16)).slice(-2)).join("") }
    function rgb(col) { return [Math.round(col.r * 255), Math.round(col.g * 255), Math.round(col.b * 255)] }
    contentWidth: availableWidth

    RowLayout {
        width: page.availableWidth
        spacing: 24

        // ---- DPI
        ColumnLayout {
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignTop
            spacing: 8
            RowLayout {
                Label { text: "DPI"; font.pixelSize: 18; font.bold: true }
                Item { Layout.fillWidth: true }
                Label { text: t("Poziomy DPI") }
                SpinBox {
                    from: 1; to: 8
                    value: win.cfg.dpi_count
                    onValueModified: win.edit(c => { c.dpi_count = value; c.dpi_active = Math.min(c.dpi_active, value - 1) })
                }
            }
            Label {
                text: t("Kliknij numer poziomu, aby go włączyć. Przycisk DPI przełącza między poziomami.")
                opacity: 0.7
                wrapMode: Text.WordWrap
                Layout.fillWidth: true
            }
            ButtonGroup { id: levelGroup }
            Repeater {
                model: win.cfg.dpi_count
                delegate: RowLayout {
                    id: lv
                    required property int index
                    readonly property var level: win.cfg.dpi[index]
                    Layout.fillWidth: true
                    spacing: 8
                    RadioButton {
                        ButtonGroup.group: levelGroup
                        text: t("DPI {n}").replace("{n}", lv.index + 1)
                        checked: win.cfg.dpi_active === lv.index
                        onClicked: win.edit(c => c.dpi_active = lv.index)
                        Layout.preferredWidth: 90
                    }
                    ColorSwatch {
                        color: page.hex(lv.level.color)
                        onClicked: { colorDlg.level = lv.index; colorDlg.selectedColor = color; colorDlg.open() }
                    }
                    Slider {
                        id: sl
                        Layout.fillWidth: true
                        from: 50; to: 26000; stepSize: 50
                        snapMode: Slider.SnapAlways
                        value: lv.level.dpi
                        onMoved: spin.value = value
                        onPressedChanged: if (!pressed && value !== lv.level.dpi) win.edit(c => c.dpi[lv.index].dpi = value)
                    }
                    SpinBox {
                        id: spin
                        from: 50; to: 26000; stepSize: 50
                        editable: true
                        value: lv.level.dpi
                        textFromValue: (v) => v.toString()
                        valueFromText: (s) => parseInt(s)
                        Layout.preferredWidth: 130
                        onValueModified: win.edit(c => c.dpi[lv.index].dpi = Math.round(value / 50) * 50)
                    }
                }
            }
        }

        // ---- prawa kolumna
        ColumnLayout {
            Layout.alignment: Qt.AlignTop
            Layout.preferredWidth: 300
            spacing: 14

            GroupBox {
                title: t("Szybkość raportowania")
                Layout.fillWidth: true
                GridLayout {
                    columns: 2
                    Repeater {
                        model: [125, 250, 500, 1000]
                        RadioButton {
                            required property int modelData
                            text: modelData + " Hz"
                            checked: win.cfg.polling_hz === modelData
                            onClicked: win.edit(c => c.polling_hz = modelData)
                        }
                    }
                }
            }

            GroupBox {
                title: t("Wysokość odrywania (LOD)")
                Layout.fillWidth: true
                RowLayout {
                    RadioButton { text: "1 mm"; checked: win.cfg.lod_mm === 1; onClicked: win.edit(c => c.lod_mm = 1) }
                    RadioButton { text: "2 mm"; checked: win.cfg.lod_mm === 2; onClicked: win.edit(c => c.lod_mm = 2) }
                }
            }

            GroupBox {
                title: t("Sensor")
                Layout.fillWidth: true
                ColumnLayout {
                    CheckBox {
                        text: "Motion sync"
                        checked: win.cfg.motion_sync
                        onClicked: win.edit(c => c.motion_sync = checked)
                    }
                    CheckBox {
                        text: t("Prostowanie linii (Predykcja)")
                        checked: win.cfg.angle_snap
                        onClicked: win.edit(c => c.angle_snap = checked)
                    }
                    CheckBox {
                        text: t("Tłumienie drgań (Jitter)")
                        checked: win.cfg.ripple
                        onClicked: win.edit(c => c.ripple = checked)
                    }
                }
            }

            GroupBox {
                title: t("Uśpienie")
                Layout.fillWidth: true
                RowLayout {
                    Label { text: t("Po bezczynności") }
                    ComboBox {
                        id: sleepBox
                        readonly property var secs: {
                            let v = [60, 120, 180, 300, 600, 900, 1200, 1800, 2550]
                            if (v.indexOf(win.cfg.sleep_s) < 0) { v.push(win.cfg.sleep_s); v.sort((a, b) => a - b) }
                            return v
                        }
                        model: secs.map(s => s % 60 === 0 ? (s / 60) + " min" : Math.floor(s / 60) + " min " + (s % 60) + " s")
                        currentIndex: secs.indexOf(win.cfg.sleep_s)
                        onActivated: (i) => win.edit(c => c.sleep_s = secs[i])
                    }
                }
            }
        }
    }

    ColorDialog {
        id: colorDlg
        property int level: 0
        title: t("Kolor poziomu DPI")
        onAccepted: { const v = page.rgb(selectedColor); win.edit(c => c.dpi[level].color = v) }
    }
}
