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

    // "system" takes the colours of the desktop colour scheme (Breeze etc.),
    // "light"/"dark" force Sortex' own palette.
    readonly property bool forced: mode === "light" || mode === "dark"
    function mix(a, b, t) { return Qt.rgba(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, 1) }

    readonly property color bg:        forced ? (dark ? "#14191f" : "#f3f5f8") : sys.window
    readonly property color surface:   forced ? (dark ? "#1b2129" : "#ffffff") : sys.base
    readonly property color surface2:  forced ? (dark ? "#222a34" : "#eef1f5") : mix(sys.window, sys.base, 0.5)
    readonly property color surface3:  forced ? (dark ? "#2a3440" : "#e3e8ee") : mix(sys.window, sys.windowText, 0.08)
    readonly property color border:    forced ? (dark ? "#323c48" : "#d8dee6") : mix(sys.window, sys.windowText, 0.2)
    readonly property color text:      forced ? (dark ? "#e6ebf1" : "#18202b") : sys.windowText
    readonly property color muted:     forced ? (dark ? "#94a2b2" : "#5d6b7c") : mix(sys.windowText, sys.window, 0.35)
    readonly property color faint:     forced ? (dark ? "#6b7888" : "#8a97a6") : mix(sys.windowText, sys.window, 0.5)
    readonly property color accent:    forced ? (dark ? "#6fb0e6" : "#2b6aa3") : sys.highlight
    readonly property color accentText: forced ? (dark ? "#0f1720" : "#ffffff") : sys.highlightedText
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
