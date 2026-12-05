import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Controls.Material
import de.sortex.app

// Lists the upload tags in Paperless and deletes all documents of one upload.
Dialog {
    id: dlg
    title: "Upload zurücknehmen"
    modal: true
    Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, sx.dark ? 0.55 : 0.32) }
    anchors.centerIn: Overlay.overlay
    width: 560
    property var tags: []
    property bool loading: false
    property int selected: -1
    property bool confirming: false

    function step() {
        if (selected < 0) return
        if (!confirming) { confirming = true; return }
        const t = tags[selected]
        Backend.revertUpload(t.id, t.name)
        close()
    }
    onOpened: lv.forceActiveFocus()
    onAboutToShow: { loading = true; tags = []; selected = -1; confirming = false; Backend.listUploadTags() }
    Connections {
        target: Backend
        function onUploadTagsReady(json) { dlg.tags = JSON.parse(json); dlg.loading = false; dlg.selected = dlg.tags.length > 0 ? 0 : -1 }
    }
    footer: DialogButtonBox {
        Button {
            text: dlg.confirming ? "Endgültig löschen (Enter)" : "Löschen … (Enter)"
            enabled: dlg.selected >= 0 && dlg.tags[dlg.selected].count >= 0
            highlighted: dlg.confirming
            Material.accent: sx.error
            onClicked: dlg.step()
        }
        Button { text: "Abbrechen"; DialogButtonBox.buttonRole: DialogButtonBox.RejectRole }
    }

    contentItem: ColumnLayout {
        spacing: 10
        Label { Layout.fillWidth: true; wrapMode: Text.WordWrap; color: sx.text
                text: "Jeder Upload hat in Paperless ein eigenes Tag. Alle Dokumente mit diesem Tag werden gelöscht, danach das Tag selbst." }
        BusyIndicator { running: dlg.loading; visible: running; Layout.alignment: Qt.AlignHCenter }
        Label { visible: !dlg.loading && dlg.tags.length === 0; text: "Keine Sortex-Uploads in Paperless gefunden."; color: sx.muted }
        ListView {
            id: lv
            Layout.fillWidth: true
            Layout.preferredHeight: Math.min(260, contentHeight)
            clip: true
            model: dlg.tags
            focus: true
            currentIndex: dlg.selected
            Keys.onUpPressed: { dlg.selected = Math.max(0, dlg.selected - 1); dlg.confirming = false }
            Keys.onDownPressed: dlg.selected = Math.min(dlg.tags.length - 1, dlg.selected + 1)
            Keys.onReturnPressed: dlg.step()
            Keys.onEnterPressed: dlg.step()
            delegate: Rectangle {
                required property var modelData
                required property int index
                width: lv.width; height: 40; radius: 6
                color: index === dlg.selected ? sx.tint(sx.accent, 0.2) : "transparent"
                RowLayout {
                    anchors.fill: parent; anchors.leftMargin: 10; anchors.rightMargin: 10
                    Label { text: modelData.name; Layout.fillWidth: true; font.family: sx.mono; color: sx.text }
                    Label { text: modelData.count + " Dokumente"; color: sx.muted }
                }
                TapHandler { onTapped: { dlg.selected = index; dlg.confirming = false } }
            }
        }
        Label {
            visible: dlg.confirming
            Layout.fillWidth: true; wrapMode: Text.WordWrap
            color: sx.error; font.weight: Font.DemiBold
            text: dlg.selected >= 0 ? dlg.tags[dlg.selected].count + " Dokumente werden in Paperless gelöscht. Das lässt sich nicht rückgängig machen." : ""
        }
    }
}
