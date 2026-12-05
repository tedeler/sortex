import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import de.sortex.app

// Shows the documents before extracting: file name, date, keywords, pages.
Dialog {
    id: dlg
    title: "Vorschau: Extrahieren"
    modal: true
    Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, sx.dark ? 0.55 : 0.32) }
    anchors.centerIn: Overlay.overlay
    width: Math.min(900, (parent ? parent.width : 900) - 60)
    height: Math.min(640, (parent ? parent.height : 640) - 60)

    property var plan: ({ documents: [], pages: 0, exported: 0, deleted: 0, duplicates: 0, reordered: false })
    signal confirmed()
    signal showRow(int row)

    function show() {
        plan = JSON.parse(Backend.exportPlan())
        open()
    }
    onOpened: startBtn.forceActiveFocus()
    onAccepted: confirmed()

    footer: DialogButtonBox {
        Button { id: startBtn; text: "Extrahieren"; highlighted: true; DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
                 Keys.onReturnPressed: dlg.accept(); Keys.onEnterPressed: dlg.accept() }
        Button { text: "Abbrechen"; DialogButtonBox.buttonRole: DialogButtonBox.RejectRole }
    }

    contentItem: ColumnLayout {
        spacing: 10
        Label {
            Layout.fillWidth: true
            wrapMode: Text.WordWrap
            color: sx.text
            text: dlg.plan.documents.length + " Dokumente mit " + dlg.plan.exported + " Seiten werden geschrieben"
                  + (dlg.plan.deleted > 0 ? ", " + dlg.plan.deleted + " gelöschte Seiten kommen in „geloeschte-seiten.pdf“" : "")
                  + " (" + dlg.plan.pages + " Seiten insgesamt)."
        }
        Label {
            Layout.fillWidth: true
            visible: dlg.plan.duplicates > 0
            wrapMode: Text.WordWrap
            color: sx.warn
            text: dlg.plan.duplicates + " Dateiname(n) gibt es mehrfach; sie bekommen _v2, _v3 …"
        }
        Label {
            Layout.fillWidth: true
            visible: dlg.plan.reordered
            wrapMode: Text.WordWrap
            color: sx.muted
            text: "Seiten wurden verschoben. Der Stempel nennt weiter die Nummer im Papierstapel."
        }
        // header
        RowLayout {
            Layout.fillWidth: true
            spacing: 10
            Label { text: "Nr."; Layout.preferredWidth: 34; color: sx.muted; font.pixelSize: 12; font.weight: Font.DemiBold }
            Label { text: "Datei"; Layout.fillWidth: true; color: sx.muted; font.pixelSize: 12; font.weight: Font.DemiBold }
            Label { text: "Seiten"; Layout.preferredWidth: 60; color: sx.muted; font.pixelSize: 12; font.weight: Font.DemiBold }
            Label { text: "Seitennummern"; Layout.preferredWidth: 170; color: sx.muted; font.pixelSize: 12; font.weight: Font.DemiBold }
        }
        ListView {
            id: docs
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            model: dlg.plan.documents
            boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
            delegate: Rectangle {
                required property var modelData
                required property int index
                width: docs.width
                height: 34
                color: index % 2 ? sx.surface2 : "transparent"
                RowLayout {
                    anchors.fill: parent
                    spacing: 10
                    Label { text: modelData.no; Layout.preferredWidth: 34; color: sx.muted; leftPadding: 4 }
                    Label {
                        Layout.fillWidth: true
                        text: modelData.file
                        elide: Text.ElideMiddle
                        font.family: sx.mono
                        color: sx.text
                    }
                    Label { text: modelData.pages; Layout.preferredWidth: 60; color: sx.text }
                    Label { text: modelData.numbers; Layout.preferredWidth: 170; elide: Text.ElideRight; color: sx.muted }
                }
                TapHandler {
                    onDoubleTapped: { dlg.reject(); dlg.showRow(modelData.firstRow) }
                }
                ToolTip.visible: rowHov.hovered
                ToolTip.delay: 700
                ToolTip.text: modelData.date + " · " + modelData.keywords + "\nDoppelklick zeigt die erste Seite"
                HoverHandler { id: rowHov }
            }
        }
    }
}
