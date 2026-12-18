import QtQuick

// Polski (pl) – język źródłowy.
// Nowy język: skopiuj Lang_en.qml jako Lang_<kod>.qml (np. Lang_it.qml), zmień code i name
// i przetłumacz wartości. Klucze (lewa strona) to oryginalne teksty polskie – nie zmieniaj ich.
// Brakujące teksty zostaną pokazane po angielsku. Plik zostanie wykryty przy kompilacji.
QtObject {
    readonly property string code: "pl"
    readonly property string name: "Polski"
    readonly property var strings: ({})
}
