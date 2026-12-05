import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import de.sortex.app

// Result of "Export prüfen": run.json compared with the files on disk.
Dialog {
    id: dlg
    title: "Export prüfen"
    modal: true
    Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, sx.dark ? 0.55 : 0.32) }
    anchors.centerIn: Overlay.overlay
    width: 600

    property var res: ({})
    property bool afterExtract: false
    signal toUpload()

    function show(json, extracted) {
        res = JSON.parse(json)
        afterExtract = extracted
        title = extracted ? "Extrahiert" : "Export prüfen"
        open()
    }
    onOpened: okBtn.forceActiveFocus()

    footer: DialogButtonBox {
        Button { id: okBtn; text: dlg.afterExtract ? "Zum Upload" : "Schließen"; highlighted: true
                 DialogButtonBox.buttonRole: dlg.afterExtract ? DialogButtonBox.AcceptRole : DialogButtonBox.RejectRole
                 Keys.onReturnPressed: dlg.afterExtract ? dlg.accept() : dlg.reject() }
        Button { visible: dlg.afterExtract; text: "Schließen"; DialogButtonBox.buttonRole: DialogButtonBox.RejectRole }
    }
    onAccepted: if (afterExtract) toUpload()

    contentItem: ColumnLayout {
        spacing: 10
        Label {
            Layout.fillWidth: true
            visible: dlg.res.error !== undefined
            wrapMode: Text.WordWrap
            color: sx.error
            text: dlg.res.error !== undefined ? dlg.res.error : ""
        }
        Label {
            Layout.fillWidth: true
            visible: dlg.res.error === undefined
            wrapMode: Text.WrapAnywhere
            color: sx.muted
            text: dlg.res.runDir || ""
        }
        Rectangle {
            Layout.fillWidth: true
            visible: dlg.res.error === undefined
            radius: 8
            color: sx.tint(dlg.res.ok ? sx.ok : sx.error, 0.15)
            border.color: dlg.res.ok ? sx.ok : sx.error
            implicitHeight: status.implicitHeight + 20
            Label {
                id: status
                anchors.centerIn: parent
                width: parent.width - 24
                wrapMode: Text.WordWrap
                font.weight: Font.DemiBold
                color: sx.text
                text: dlg.res.ok ? "✓ Alle Dokumente sind vollständig geschrieben."
                                    : "✗ " + (dlg.res.problems ? dlg.res.problems.length : 0) + " Abweichung(en)"
            }
        }
        GridLayout {
            visible: dlg.res.error === undefined
            columns: 3
            columnSpacing: 24
            rowSpacing: 4
            Label { text: ""; }
            Label { text: "erwartet"; color: sx.muted; font.pixelSize: 12 }
            Label { text: "gefunden"; color: sx.muted; font.pixelSize: 12 }
            Label { text: "Dokumente"; color: sx.text }
            Label { text: dlg.res.expectedDocuments !== undefined ? dlg.res.expectedDocuments : ""; color: sx.text }
            Label { text: dlg.res.foundDocuments !== undefined ? dlg.res.foundDocuments : ""; color: sx.text }
            Label { text: "Seiten"; color: sx.text }
            Label { text: dlg.res.expectedPages !== undefined ? dlg.res.expectedPages : ""; color: sx.text }
            Label { text: dlg.res.foundPages !== undefined ? dlg.res.foundPages : ""; color: sx.text }
        }
        ScrollView {
            Layout.fillWidth: true
            Layout.preferredHeight: Math.min(problems.implicitHeight, 220)
            visible: dlg.res.problems !== undefined && dlg.res.problems.length > 0
            clip: true
            Column {
                id: problems
                width: parent.width
                spacing: 2
                Repeater {
                    model: dlg.res.problems || []
                    delegate: Label { required property string modelData; text: "• " + modelData; color: sx.error; wrapMode: Text.WordWrap; width: problems.width }
                }
            }
        }
        Label {
            Layout.fillWidth: true
            visible: dlg.afterExtract
            wrapMode: Text.WordWrap
            color: sx.muted
            text: "Neben run.json liegen bericht.csv (Liste der Dokumente) und, falls es gelöschte Seiten gibt, geloeschte-seiten.pdf. Jetzt zum Upload wechseln?"
        }
    }
}
