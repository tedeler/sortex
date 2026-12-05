import QtQuick

// Colours and sizes for both themes. "system" follows the desktop
// (Qt.styleHints.colorScheme where available, otherwise the palette).
QtObject {
    id: theme

    readonly property SystemPalette sys: SystemPalette { colorGroup: SystemPalette.Active }
    readonly property bool systemDark: {
        if (Qt.styleHints && Qt.styleHints.colorScheme !== undefined && Qt.Dark !== undefined)
            return Qt.styleHints.colorScheme === Qt.Dark
        return sys.window.hslLightness < 0.45
    }
    property string mode: "system"   // bound to Backend.theme in Main.qml
    readonly property bool dark: mode === "dark" || (mode !== "light" && systemDark)

    readonly property color bg:        dark ? "#14191f" : "#f3f5f8"
    readonly property color surface:   dark ? "#1b2129" : "#ffffff"
    readonly property color surface2:  dark ? "#222a34" : "#eef1f5"
    readonly property color surface3:  dark ? "#2a3440" : "#e3e8ee"
    readonly property color border:    dark ? "#323c48" : "#d8dee6"
    readonly property color text:      dark ? "#e6ebf1" : "#18202b"
    readonly property color muted:     dark ? "#94a2b2" : "#5d6b7c"
    readonly property color faint:     dark ? "#6b7888" : "#8a97a6"
    readonly property color accent:    dark ? "#6fb0e6" : "#2b6aa3"
    readonly property color accentText: dark ? "#0f1720" : "#ffffff"
    readonly property color viewerBg:  dark ? "#0e1216" : "#d9dfe6"

    readonly property color first:  dark ? "#47c27d" : "#2f9e5f"
    readonly property color follow: dark ? "#f0c14b" : "#d99a12"
    readonly property color remove: dark ? "#ef6b6b" : "#d14848"
    readonly property color warn:   dark ? "#f0a64b" : "#c7741a"
    readonly property color ok:     first
    readonly property color error:  remove

    function categoryColor(cat) {
        if (cat === "first") return first
        if (cat === "follow") return follow
        if (cat === "delete") return remove
        return "transparent"
    }
    function tint(c, a) { return Qt.rgba(c.r, c.g, c.b, a) }
    function rowTint(cat) {
        if (cat === "undefined") return "transparent"
        return tint(categoryColor(cat), dark ? 0.16 : 0.13)
    }

    readonly property int radius: 8
    readonly property int rowHeight: 96
    readonly property string mono: "monospace"
}
