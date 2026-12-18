import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import pl.zircon

ApplicationWindow {
    function t(s) { return Zircon.tr(s, Zircon.language + Zircon.revision) }

    id: win
    width: 1000
    height: 680
    minimumWidth: 860
    minimumHeight: 560
    // okno pokazuje Component.onCompleted (przy --minimized zostaje w zasobniku)
    visible: false
    title: "Genesis Zircon XIII"

    // Ustawiane z cpp/app.cpp przed utworzeniem okna.
    property bool startHidden: false
    property bool trayAvailable: false

    property bool trayPref: true
    property bool closeToTray: true
    readonly property bool trayEnabled: trayAvailable && trayPref
    signal trayMessage(string title, string text)
    // Kolor kropki w ikonie zasobnika = kolor aktywnego poziomu DPI (pusty = mysz niepołączona).
    readonly property string trayColor: {
        if (!cfg || !Zircon.connected) return ""
        const c = cfg.dpi[cfg.dpi_active].color
        return "#" + c.map(v => ("0" + v.toString(16)).slice(-2)).join("")
    }

    // Ustawienia myszy (obiekt JS zgodny z zircon_core::Settings); null = jeszcze nie wczytano.
    property var cfg: null

    function reloadSettings() {
        trayPref = Zircon.setting_bool("tray", true)
        closeToTray = Zircon.setting_bool("close_to_tray", true)
    }

    // Zmiana ustawień: kopia obiektu, zmiana, zapis do myszy po krótkiej chwili (łączy szybkie zmiany).
    function edit(fn) {
        if (!cfg) return
        const c = JSON.parse(JSON.stringify(cfg))
        fn(c)
        cfg = c
        applyTimer.restart()
    }

    Timer {
        id: applyTimer
        interval: 350
        onTriggered: if (win.cfg) Zircon.apply(JSON.stringify(win.cfg))
    }

    Connections {
        target: Zircon
        function onSettings_revisionChanged() {
            // nie nadpisuj zmian, które jeszcze czekają na wysłanie
            if (!applyTimer.running && Zircon.settings.length > 0)
                win.cfg = JSON.parse(Zircon.settings)
        }
        function onError_revisionChanged() {
            if (Zircon.error.length > 0) {
                if (win.visible) win.showError(Zircon.error)
                else win.trayMessage("Zircon XIII", Zircon.error)
            }
        }
    }

    // ---- języki: plik qml/lang/Lang_<kod>.qml, brakujące teksty po angielsku (poza polskim)

    function langObject(code) {
        const comp = Qt.createComponent("lang/Lang_" + code + ".qml")
        if (comp.status !== Component.Ready) {
            console.warn("Brak pliku języka", code, comp.errorString())
            return null
        }
        return comp.createObject(win)
    }

    function loadLanguage(code) {
        const lang = langObject(code)
        if (!lang) {
            if (code !== "en") loadLanguage("en")
            return
        }
        let strings = {}
        if (code !== "pl") {
            const fallback = langObject("en")
            if (fallback) {
                Object.assign(strings, fallback.strings)
                fallback.destroy()
            }
        }
        Object.assign(strings, lang.strings)
        lang.destroy()
        Zircon.set_app_language(code, JSON.stringify(strings))
    }

    function showError(msg) {
        errorText.text = msg
        errorDialog.open()
    }

    // ---- zasobnik (wywoływane z cpp/app.cpp)

    function showWindow() {
        win.show()
        win.raise()
        win.requestActivate()
    }

    function toggleWindow() {
        if (win.visible && win.active) win.hide()
        else showWindow()
    }

    function applyDpiLevel(index) {
        if (cfg && index < cfg.dpi_count) {
            edit(c => c.dpi_active = index)
            if (!win.visible)
                trayMessage("Zircon XIII", "DPI " + cfg.dpi[index].dpi)
        }
    }

    function trayMenu() {
        let levels = []
        if (cfg) {
            for (let i = 0; i < cfg.dpi_count; i++)
                levels.push({ index: i, label: (i + 1) + ": " + cfg.dpi[i].dpi + " DPI", active: i === cfg.dpi_active })
        }
        let tip = "Zircon XIII"
        if (Zircon.connected && Zircon.link === "receiver") tip += " – " + t("bateria") + " " + Zircon.battery + " %"
        return { tooltip: tip, show: t("Pokaż okno"), levelsTitle: "DPI", levels: levels, quit: t("Zakończ") }
    }

    onClosing: (close) => {
        if (trayEnabled && closeToTray) {
            close.accepted = false
            win.hide()
            if (!Zircon.setting_bool("tray_hint_shown", false)) {
                Zircon.set_setting_bool("tray_hint_shown", true)
                trayMessage("Zircon XIII", t("Program działa dalej w zasobniku. Kliknij ikonę, aby otworzyć okno; „Zakończ” w jej menu zamyka program."))
            }
        } else {
            Qt.quit()
        }
    }

    Rectangle {
        id: root
        anchors.fill: parent
        color: win.palette.window

        ColumnLayout {
            anchors.fill: parent
            spacing: 0

            // ---- nagłówek: nazwa, połączenie, bateria
            Rectangle {
                Layout.fillWidth: true
                implicitHeight: head.implicitHeight + 20
                color: Qt.darker(win.palette.window, 1.08)
                RowLayout {
                    id: head
                    anchors.fill: parent
                    anchors.leftMargin: 16
                    anchors.rightMargin: 12
                    spacing: 14
                    Label {
                        text: "GENESIS  ZIRCON XIII"
                        font.pixelSize: 20
                        font.bold: true
                        font.letterSpacing: 1
                    }
                    Item { Layout.fillWidth: true }
                    BusyIndicator {
                        running: Zircon.busy
                        visible: Zircon.busy
                        Layout.preferredWidth: 26
                        Layout.preferredHeight: 26
                    }
                    Label {
                        text: !Zircon.connected ? t("Nie połączono")
                              : Zircon.link === "cable" ? t("Kabel USB-C") : t("Odbiornik 2.4 GHz")
                        opacity: 0.8
                    }
                    // bateria (na kablu mysz się ładuje)
                    Row {
                        visible: Zircon.connected
                        spacing: 6
                        Rectangle {
                            width: 30; height: 14; radius: 3
                            anchors.verticalCenter: parent.verticalCenter
                            color: "transparent"
                            border.color: win.palette.windowText
                            border.width: 1.5
                            Rectangle {
                                x: 2; y: 2; height: parent.height - 4
                                width: Math.max(1, (parent.width - 4) * Math.min(100, Zircon.battery) / 100)
                                radius: 1.5
                                color: Zircon.battery <= 15 ? "#e04040" : Zircon.battery <= 35 ? "#e0a030" : "#3cb371"
                            }
                            Rectangle {
                                x: parent.width; y: 4; width: 3; height: 6; radius: 1
                                color: win.palette.windowText
                            }
                        }
                        Label {
                            text: Zircon.link === "cable" ? "⚡" : Zircon.battery + " %"
                            anchors.verticalCenter: parent.verticalCenter
                        }
                    }
                    ToolButton {
                        text: "⟳"
                        font.pixelSize: 18
                        enabled: !Zircon.busy
                        ToolTip.visible: hovered
                        ToolTip.text: t("Odczytaj ustawienia z myszy")
                        onClicked: Zircon.refresh()
                    }
                }
            }

            // ---- mysz śpi
            Rectangle {
                Layout.fillWidth: true
                visible: Zircon.waiting
                implicitHeight: wakeLabel.implicitHeight + 14
                color: Qt.rgba(0.95, 0.65, 0.1, 0.25)
                Label {
                    id: wakeLabel
                    anchors.centerIn: parent
                    width: parent.width - 24
                    horizontalAlignment: Text.AlignHCenter
                    wrapMode: Text.WordWrap
                    text: t("Mysz nie odpowiada – pewnie śpi. Rusz nią albo kliknij, a zmiany zostaną zapisane.")
                }
            }

            TabBar {
                id: tabs
                Layout.fillWidth: true
                TabButton { text: t("Przyciski") }
                TabButton { text: t("Wydajność") }
                TabButton { text: t("Podświetlenie") }
                TabButton { text: t("Ustawienia") }
            }

            StackLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                currentIndex: tabs.currentIndex

                // zakładki ustawień myszy (dopóki nie wczytano – komunikat)
                Repeater {
                    model: 3
                    Item {
                        Loader {
                            anchors.fill: parent
                            anchors.margins: 14
                            active: win.cfg !== null
                            sourceComponent: index === 0 ? buttonsPage : index === 1 ? perfPage : lightPage
                        }
                        ColumnLayout {
                            anchors.centerIn: parent
                            visible: win.cfg === null
                            spacing: 12
                            Label {
                                Layout.alignment: Qt.AlignHCenter
                                text: Zircon.busy ? t("Wczytywanie ustawień z myszy…")
                                      : t("Nie udało się odczytać ustawień myszy.")
                                font.pixelSize: 16
                            }
                            Button {
                                Layout.alignment: Qt.AlignHCenter
                                visible: !Zircon.busy
                                text: t("Spróbuj ponownie")
                                onClicked: Zircon.refresh()
                            }
                        }
                    }
                }

                SettingsPage {
                    trayAvailable: win.trayAvailable
                    onLanguageChosen: (code) => win.loadLanguage(code)
                    onSettingsChanged: win.reloadSettings()
                }
            }
        }
    }

    Component { id: buttonsPage; ButtonsPage {} }
    Component { id: perfPage; PerformancePage {} }
    Component { id: lightPage; LightingPage {} }

    Dialog {
        id: errorDialog
        anchors.centerIn: parent
        modal: true
        title: t("Błąd")
        standardButtons: Dialog.Ok
        width: Math.min(win.width - 60, 640)
        Label {
            id: errorText
            width: parent.width
            wrapMode: Text.WordWrap
            textFormat: Text.PlainText
        }
    }

    // bateria i połączenie co minutę (bez czytania całej pamięci)
    Timer {
        interval: 60000
        repeat: true
        running: true
        onTriggered: Zircon.poll()
    }

    Component.onCompleted: {
        reloadSettings()
        loadLanguage(Zircon.language)
        Zircon.refresh()
        if (!startHidden) win.show()
    }

    // Tryb testowy (ZIRCON_SCREENSHOT): zrzut każdej zakładki do pliku i wyjście.
    Timer {
        id: shot
        property int tab: 0
        readonly property string base: Zircon.screenshot_path()
        interval: 1500
        running: base.length > 0
        onTriggered: {
            const n = tab
            root.grabToImage(r => {
                r.saveToFile(shot.base + "-" + n + ".png")
                if (n === tabs.count - 1) Qt.quit()
                else { shot.tab = n + 1; tabs.currentIndex = n + 1; shot.interval = 600; shot.start() }
            })
        }
    }
}
