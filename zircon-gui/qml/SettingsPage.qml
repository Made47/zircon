import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs
import QtQuick.Layouts
import pl.zircon

// Ustawienia programu, eksport/import i informacje.
ScrollView {
    id: page
    function t(s) { return Zircon.tr(s, Zircon.language + Zircon.revision) }
    property bool trayAvailable: false
    signal languageChosen(string code)
    signal settingsChanged()
    contentWidth: availableWidth

    // nazwy języków z plików Lang_<kod>.qml
    readonly property var langCodes: JSON.parse(Zircon.languages_json())
    readonly property var langNames: langCodes.map(code => {
        const comp = Qt.createComponent("lang/Lang_" + code + ".qml")
        if (comp.status !== Component.Ready) return code
        const o = comp.createObject(page)
        const n = o.name
        o.destroy()
        return n
    })

    ColumnLayout {
        width: Math.min(page.availableWidth - 28, 720)
        x: 14
        spacing: 16

        Item { implicitHeight: 4 }

        GroupBox {
            title: t("Program")
            Layout.fillWidth: true
            ColumnLayout {
                anchors.fill: parent
                RowLayout {
                    Label { text: t("Język") }
                    ComboBox {
                        Layout.preferredWidth: 220
                        model: page.langNames
                        currentIndex: page.langCodes.indexOf(Zircon.language)
                        onActivated: (i) => page.languageChosen(page.langCodes[i])
                    }
                }
                CheckBox {
                    text: t("Ikona w zasobniku systemowym")
                    enabled: page.trayAvailable
                    checked: Zircon.setting_bool("tray", true)
                    onClicked: { Zircon.set_setting_bool("tray", checked); page.settingsChanged() }
                }
                CheckBox {
                    text: t("Zamknięcie okna chowa program do zasobnika")
                    enabled: page.trayAvailable
                    checked: Zircon.setting_bool("close_to_tray", true)
                    onClicked: { Zircon.set_setting_bool("close_to_tray", checked); page.settingsChanged() }
                }
                CheckBox {
                    text: t("Uruchamiaj razem z systemem (w zasobniku)")
                    checked: Zircon.autostart_enabled()
                    onClicked: {
                        const err = Zircon.set_autostart(checked)
                        if (err) { checked = !checked; win.showError(err) }
                    }
                }
            }
        }

        GroupBox {
            title: t("Ustawienia myszy w pliku")
            Layout.fillWidth: true
            ColumnLayout {
                anchors.fill: parent
                Label {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    opacity: 0.7
                    text: t("Zapisz wszystkie ustawienia (DPI, przyciski, podświetlenie) do pliku i wczytaj je później – np. po resecie myszy albo na innym komputerze.")
                }
                RowLayout {
                    Button {
                        text: t("Eksportuj…")
                        enabled: win.cfg !== null
                        onClicked: saveDlg.open()
                    }
                    Button {
                        text: t("Importuj…")
                        enabled: win.cfg !== null
                        onClicked: openDlg.open()
                    }
                }
            }
        }

        GroupBox {
            title: t("Urządzenie")
            Layout.fillWidth: true
            GridLayout {
                columns: 2
                columnSpacing: 16
                Label { text: t("Połączenie"); opacity: 0.7 }
                Label {
                    text: !Zircon.connected ? t("Nie połączono")
                          : Zircon.link === "cable" ? t("Kabel USB-C") : t("Odbiornik 2.4 GHz")
                }
                Label { text: t("Bateria"); opacity: 0.7; visible: Zircon.connected }
                Label { text: Zircon.battery + " %"; visible: Zircon.connected }
                Label { text: t("Identyfikator"); opacity: 0.7; visible: Zircon.connected }
                Label { text: Zircon.device_info; visible: Zircon.connected }
            }
        }

        GroupBox {
            title: t("O programie")
            Layout.fillWidth: true
            Label {
                width: parent.width
                wrapMode: Text.WordWrap
                textFormat: Text.StyledText
                onLinkActivated: (l) => Qt.openUrlExternally(l)
                text: "<b>zircon-gui " + Zircon.version() + "</b><br>" +
                      t("Otwarty program do konfiguracji myszy Genesis Zircon XIII bez oprogramowania producenta.") + "<br>" +
                      t("Program powstał z pomocą sztucznej inteligencji (Claude).") + "<br>" +
                      t("Licencja MIT. Genesis i Zircon są znakami towarowymi Impakt S.A.; projekt nie jest z nimi powiązany.")
            }
        }
    }

    FileDialog {
        id: saveDlg
        title: t("Eksportuj ustawienia")
        fileMode: FileDialog.SaveFile
        defaultSuffix: "json"
        nameFilters: [t("Ustawienia Zircon (*.json)")]
        onAccepted: {
            const err = Zircon.export_file(selectedFile, JSON.stringify(win.cfg))
            if (err) win.showError(err)
        }
    }

    FileDialog {
        id: openDlg
        title: t("Importuj ustawienia")
        fileMode: FileDialog.OpenFile
        nameFilters: [t("Ustawienia Zircon (*.json)")]
        onAccepted: {
            const r = JSON.parse(Zircon.import_file(selectedFile))
            if (r.error) { win.showError(r.error); return }
            win.edit(c => Object.assign(c, r.settings))
        }
    }
}
