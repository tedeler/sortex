import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import de.sortex.app

// Confirms keywords that are used for the very first time (typo guard).
Dialog {
    id: dlg
    title: "Neue Keywords anlegen?"
    modal: true
    Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, sx.dark ? 0.55 : 0.32) }
    anchors.centerIn: Overlay.overlay
    width: 480
    property var rows: []
    property string text: ""
    property var words: []
    signal confirmed(var rows, string text)

    function ask(r, t, w) { rows = r; text = t; words = w; open() }

    onOpened: createBtn.forceActiveFocus()
    footer: DialogButtonBox {
        Button { id: createBtn; text: "Anlegen (Enter)"; DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole; highlighted: true
                 Keys.onReturnPressed: dlg.accept(); Keys.onEnterPressed: dlg.accept() }
        Button { text: "Korrigieren (Esc)"; DialogButtonBox.buttonRole: DialogButtonBox.RejectRole }
    }
    onAccepted: { Backend.confirmKeywords(dlg.text); dlg.confirmed(dlg.rows, dlg.text) }

    contentItem: ColumnLayout {
        spacing: 10
        Label {
            Layout.fillWidth: true; wrapMode: Text.WordWrap; color: sx.text
            text: dlg.words.length === 1 ? "Dieses Keyword gibt es in Paperless noch nicht:" : "Diese Keywords gibt es in Paperless noch nicht:"
        }
        Flow {
            Layout.fillWidth: true
            spacing: 6
            Repeater {
                model: dlg.words
                delegate: Rectangle {
                    required property string modelData
                    radius: 12; height: 26; width: l.implicitWidth + 20
                    color: sx.tint(sx.warn, 0.2); border.color: sx.warn
                    Label { id: l; anchors.centerIn: parent; text: parent.modelData; color: sx.text; font.weight: Font.DemiBold }
                }
            }
        }
        Label { Layout.fillWidth: true; wrapMode: Text.WordWrap; color: sx.muted; font.pixelSize: 12
                text: "Tippfehler? Mit „Korrigieren“ geht es zurück in das Feld." }
    }
}
