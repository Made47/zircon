import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import pl.zircon

// Przypisanie funkcji do przycisków 1–7.
Item {
    id: page
    function t(s) { return Zircon.tr(s, Zircon.language + Zircon.revision) }

    // przycisk w GUI (1..7) → slot w pamięci (4 i 5 są zamienione)
    readonly property var slotOf: [0, 1, 2, 4, 3, 5, 7]
    property int current: 1

    // lista wyboru: [tekst (tłumaczony przy wyświetlaniu), akcja]. Model listy nie może zależeć od języka –
    // zmiana modelu ComboBox zeruje currentIndex (wszystko pokazywało „Lewy przycisk”).
    readonly property var choices: [
        ["Lewy przycisk", { mouse: 1 }],
        ["Prawy przycisk", { mouse: 2 }],
        ["Środkowy przycisk", { mouse: 4 }],
        ["Wstecz", { mouse: 8 }],
        ["Naprzód", { mouse: 16 }],
        ["DPI pętla", "dpi_cycle"],
        ["DPI +", "dpi_up"],
        ["DPI −", "dpi_down"],
        ["Seria (Fire)", { fire: { interval: 40, count: 3 } }],
        ["Kombinacja klawiszy", "keys"],
        ["Wyłączony", "disabled"]
    ]

    function actionOf(n) { return win.cfg.buttons[slotOf[n - 1]] }

    function kindIndex(a) {
        if (a === "disabled") return 10
        if (a === "dpi_cycle") return 5
        if (a === "dpi_up") return 6
        if (a === "dpi_down") return 7
        if (typeof a === "object") {
            if (a.mouse !== undefined) return [1, 2, 4, 8, 16].indexOf(a.mouse)
            if (a.fire !== undefined) return 8
            if (a.keys !== undefined) return 9
        }
        return -1   // makro, multimedia albo nieznana funkcja – tylko opis
    }

    function setAction(n, a) {
        const slot = slotOf[n - 1]
        // lewy przycisk bez kliknięcia to pułapka – zapytaj
        if (n === 1 && JSON.stringify(a) !== JSON.stringify({ mouse: 1 })) {
            confirmLeft.pending = a
            confirmLeft.open()
            return
        }
        win.edit(c => c.buttons[slot] = a)
    }

    RowLayout {
        anchors.fill: parent
        spacing: 24

        ColumnLayout {
            Layout.fillHeight: true
            Layout.preferredWidth: 520
            spacing: 6

            Label { text: t("Przyciski"); font.pixelSize: 18; font.bold: true }
            Label {
                text: t("Wybierz funkcję każdego przycisku. Zmiany są od razu zapisywane w myszy.")
                opacity: 0.7
                wrapMode: Text.WordWrap
                Layout.fillWidth: true
            }

            Repeater {
                model: 7
                delegate: Rectangle {
                    id: row
                    required property int index
                    readonly property int n: index + 1
                    readonly property var act: page.actionOf(n)
                    readonly property int kind: page.kindIndex(act)
                    Layout.fillWidth: true
                    implicitHeight: col.implicitHeight + 10
                    radius: 6
                    color: page.current === n ? Qt.rgba(palette.highlight.r, palette.highlight.g, palette.highlight.b, 0.12) : "transparent"
                    MouseArea { anchors.fill: parent; onClicked: page.current = row.n }

                    ColumnLayout {
                        id: col
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.leftMargin: 6
                        anchors.rightMargin: 6
                        spacing: 4
                        RowLayout {
                            spacing: 10
                            Rectangle {
                                width: 26; height: 26; radius: 4
                                color: page.current === row.n ? palette.highlight : "#8a8a94"
                                Label { anchors.centerIn: parent; text: row.n; color: "white"; font.bold: true }
                            }
                            ComboBox {
                                id: cb
                                Layout.fillWidth: true
                                model: page.choices.map(c => c[0])
                                currentIndex: row.kind
                                displayText: row.kind >= 0 ? page.t(page.choices[row.kind][0]) : Zircon.action_label(JSON.stringify(row.act), Zircon.language + Zircon.revision)
                                delegate: ItemDelegate {
                                    required property var modelData
                                    required property int index
                                    width: ListView.view ? ListView.view.width : 0
                                    text: page.t(modelData)
                                    highlighted: cb.highlightedIndex === index
                                }
                                onActivated: (i) => {
                                    page.current = row.n
                                    let a = page.choices[i][1]
                                    if (a === "keys") {
                                        // zostaw istniejącą kombinację albo poczekaj na skrót
                                        if (row.kind === 9) return
                                        capture.target = row.n
                                        capture.forceActiveFocus()
                                        return
                                    }
                                    page.setAction(row.n, JSON.parse(JSON.stringify(a)))
                                }
                            }
                        }
                        // kombinacja klawiszy
                        RowLayout {
                            visible: row.kind === 9 || capture.target === row.n
                            Layout.leftMargin: 36
                            KeyCapture {
                                id: capture
                                property int target: -1
                                Layout.preferredWidth: 240
                                combo: row.kind === 9 ? Zircon.combo_text(JSON.stringify(row.act)) : ""
                                onCaptured: (s) => {
                                    const j = Zircon.combo_action(s)
                                    capture.target = -1
                                    if (j.length) page.setAction(row.n, JSON.parse(j))
                                }
                                onActiveFocusChanged: if (!activeFocus && row.kind !== 9) target = -1
                            }
                        }
                        // seria kliknięć
                        RowLayout {
                            visible: row.kind === 8
                            Layout.leftMargin: 36
                            spacing: 8
                            Label { text: t("kliknięć") }
                            SpinBox {
                                from: 1; to: 255
                                value: row.kind === 8 ? row.act.fire.count : 3
                                onValueModified: page.setAction(row.n, { fire: { interval: row.act.fire.interval, count: value } })
                            }
                            Label { text: t("odstęp [ms]") }
                            SpinBox {
                                from: 1; to: 255
                                value: row.kind === 8 ? row.act.fire.interval : 40
                                onValueModified: page.setAction(row.n, { fire: { interval: value, count: row.act.fire.count } })
                            }
                        }
                    }
                }
            }

            Item { Layout.fillHeight: true }

            RowLayout {
                spacing: 10
                Label { text: t("Debounce") }
                SpinBox {
                    from: 0; to: 30
                    value: win.cfg.debounce_ms
                    textFromValue: (v) => v + " ms"
                    valueFromText: (s) => parseInt(s)
                    onValueModified: win.edit(c => c.debounce_ms = value)
                }
                Label {
                    text: t("czas ignorowania drgań styków")
                    opacity: 0.6
                }
            }
        }

        MouseView {
            Layout.fillWidth: true
            Layout.fillHeight: true
            selected: page.current
            onPicked: (n) => page.current = n
        }
    }

    Dialog {
        id: confirmLeft
        property var pending: null
        anchors.centerIn: parent
        modal: true
        title: t("Zmienić lewy przycisk?")
        standardButtons: Dialog.Yes | Dialog.No
        Label {
            width: 420
            wrapMode: Text.WordWrap
            text: t("Bez lewego przycisku trudno obsługiwać komputer. Przywrócisz go tutaj klawiaturą albo w terminalu: zirconctl button 1 left")
        }
        onAccepted: { const a = pending; win.edit(c => c.buttons[0] = a) }
    }
}
