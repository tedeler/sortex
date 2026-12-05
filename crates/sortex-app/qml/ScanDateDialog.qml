import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import de.sortex.app

// Asks for the scan date of stacks whose metadata has none.
Dialog {
    id: dlg
    title: "Scan-Datum fehlt"
    modal: true
    Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, sx.dark ? 0.55 : 0.32) }
    closePolicy: Popup.CloseOnEscape
    anchors.centerIn: Overlay.overlay
    width: 520
    footer: DialogButtonBox {
        Button { text: "Übernehmen"; highlighted: true; DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole }
        Button { text: "Später"; DialogButtonBox.buttonRole: DialogButtonBox.RejectRole }
    }
    property var entries: []
    property string error: ""

    function ask(list) { entries = list; error = ""; open() }

    onOpened: if (rep.count > 0) rep.itemAt(0).field.forceActiveFocus()
    onAccepted: {
        for (let i = 0; i < rep.count; i++) {
            const it = rep.itemAt(i)
            const err = Backend.setScanDate(dlg.entries[i].source, it.field.text)
            if (err !== "") { error = dlg.entries[i].name + ": " + err; open(); return }
        }
    }

    contentItem: ColumnLayout {
        spacing: 10
        Label {
            Layout.fillWidth: true
            wrapMode: Text.WordWrap
            color: sx.text
            text: "Für diese Stapel steht kein Scan-Datum in der PDF. Es wird zusammen mit der Seitennummer unten auf jede Seite gedruckt; ohne Scan-Datum ist kein Extrahieren möglich."
        }
        Repeater {
            id: rep
            model: dlg.entries
            delegate: RowLayout {
                required property var modelData
                property alias field: f
                Layout.fillWidth: true
                Label { text: modelData.name; Layout.fillWidth: true; elide: Text.ElideMiddle; color: sx.text }
                TextField {
                    id: f
                    text: modelData.suggestion
                    placeholderText: "TT.MM.JJJJ"
                    font.family: sx.mono
                    Layout.preferredWidth: 150
                    selectByMouse: true
                    onAccepted: dlg.accept()
                }
            }
        }
        Label { text: "Vorgeschlagen ist das Änderungsdatum der Datei."; color: sx.muted; font.pixelSize: 11 }
        Label { visible: dlg.error !== ""; text: dlg.error; color: sx.error; wrapMode: Text.WordWrap; Layout.fillWidth: true }
    }
}
