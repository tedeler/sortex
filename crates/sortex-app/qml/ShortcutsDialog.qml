import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import de.sortex.app

Dialog {
    id: dlg
    title: "Tastenkürzel"
    modal: true
    Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, sx.dark ? 0.55 : 0.32) }
    anchors.centerIn: Overlay.overlay
    width: 640
    footer: DialogButtonBox {
        Button { text: "Schließen"; DialogButtonBox.buttonRole: DialogButtonBox.RejectRole }
    }
    readonly property var groups: [
        ["Seiten einordnen", [["F", "Erste Seite (beginnt ein Dokument)"], ["S", "Folgeseite"], ["X", "Löschen"],
                              ["↓ / ↑", "Nächste / vorherige Seite, gelöschte werden übersprungen"],
                              ["Strg+↓ / Strg+↑", "Seite für Seite, auch gelöschte"], ["Umschalt+↓ / ↑", "Auswahl erweitern"],
                              ["Bild↓ / Bild↑, Pos1 / Ende", "Größere Sprünge"], ["N", "Nächste unvollständige erste Seite"],
                              ["Alt+↑ / Alt+↓", "Seite (Auswahl) nach oben / unten verschieben; mit der Maus: Nummer ziehen"],
                              ["Strg+Alt+1 … 4", "Filter: alle / Ausgabe / gelöscht / erste Seiten"],
                              ["Strg+Alt+↑ / ↓", "Stapel nach oben / unten; mit der Maus: Stapelkopf ziehen"],
                              ["Strg+Alt+← / →", "Stapel einklappen / ausklappen; mit der Maus: Klick auf den Stapelkopf"],
                              ["Rechtsklick", "Kontextmenü der Seite"]]],
        ["Zellen", [["← / → oder Tab", "Spalte wechseln (Seite, Datum, Keywords)"], ["Enter / F2", "Zelle bearbeiten"], ["Ziffer (im Datum)", "Datumseingabe beginnt direkt mit der Ziffer"],
                    ["Enter", "Übernehmen"], ["Tab (im Datum)", "Übernehmen und weiter zu den Keywords"], ["Esc", "Abbrechen"],
                    ["Strg+C / Strg+V", "Kopieren / Einfügen (auf alle ausgewählten ersten Seiten)"], ["Entf", "Zelle leeren; in der Seiten-Spalte: Löschen (wie X)"]]],
        ["Ansicht und Drehen", [["R / Umschalt+R", "Rechts / links drehen"], ["D", "Vorgeschlagene Drehung übernehmen"],
                                ["Strg+D", "Alle Drehvorschläge übernehmen"], ["Strg++ / Strg+− / Strg+0", "Zoom / ganze Seite"],
                                ["Strg+Umschalt+Pfeile", "Ausschnitt verschieben"]]],
        ["Allgemein", [["Strg+O", "Stapel laden"], ["Strg+Alt+O", "Stapel unten anfügen (oder PDFs ins Fenster ziehen)"], ["Strg+Umschalt+O", "Beschreibung laden"], ["Strg+S", "Speichern"],
                       ["Strg+E", "Extrahieren"], ["Strg+Z / Strg+Y", "Rückgängig / Wiederholen"], ["Strg+1 / Strg+2", "Aufteilen / Upload"],
                       ["Strg+L / Strg+Umschalt+L", "Letzten Durchlauf / Verzeichnis für den Upload"], ["Strg+Enter", "Hochladen (im Upload)"], ["Strg+Umschalt+Entf", "Upload zurücknehmen"], ["Strg+,", "Einstellungen"], ["F1", "Diese Übersicht"]]]
    ]
    contentItem: ScrollView {
        implicitHeight: Math.min(col.implicitHeight, 520)
        contentWidth: availableWidth
        clip: true
        ColumnLayout {
            id: col
            width: parent.width
            spacing: 6
            Repeater {
                model: dlg.groups
                delegate: ColumnLayout {
                    required property var modelData
                    Layout.fillWidth: true
                    spacing: 4
                    Label { text: modelData[0]; font.weight: Font.DemiBold; color: sx.accent; topPadding: 6 }
                    Repeater {
                        model: modelData[1]
                        delegate: RowLayout {
                            required property var modelData
                            Layout.fillWidth: true
                            Label { text: modelData[0]; Layout.preferredWidth: 210; font.family: sx.mono; color: sx.text }
                            Label { text: modelData[1]; Layout.fillWidth: true; wrapMode: Text.WordWrap; color: sx.muted }
                        }
                    }
                }
            }
        }
    }
}
