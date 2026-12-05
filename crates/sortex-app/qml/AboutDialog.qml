import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import de.sortex.app

Dialog {
    id: dlg
    modal: true
    Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, sx.dark ? 0.55 : 0.32) }
    anchors.centerIn: Overlay.overlay
    width: 460
    footer: DialogButtonBox {
        Button { text: "Schließen"; DialogButtonBox.buttonRole: DialogButtonBox.RejectRole }
    }
    property string resultText: ""
    property string resultUrl: ""
    property bool checking: false

    onAboutToShow: { resultText = ""; resultUrl = "" }
    Connections {
        target: Backend
        function onUpdateResult(json) {
            const r = JSON.parse(json)
            dlg.checking = false
            if (!r.ok) { dlg.resultText = r.error; dlg.resultUrl = ""; return }
            if (r.newer) { dlg.resultText = "Version " + r.latest + " ist verfügbar."; dlg.resultUrl = r.url }
            else { dlg.resultText = "Sortex ist aktuell (" + r.latest + ")."; dlg.resultUrl = "" }
        }
    }

    contentItem: ColumnLayout {
        spacing: 12
        Image { source: "../assets/sortex.svg"; sourceSize.width: 96; sourceSize.height: 96; Layout.alignment: Qt.AlignHCenter }
        Label { text: "Sortex"; font.pixelSize: 26; font.weight: Font.DemiBold; Layout.alignment: Qt.AlignHCenter; color: sx.text }
        Label { text: "Version " + Backend.version; color: sx.muted; Layout.alignment: Qt.AlignHCenter }
        Label {
            Layout.fillWidth: true
            wrapMode: Text.WordWrap
            horizontalAlignment: Text.AlignHCenter
            color: sx.text
            text: "Stapel-Scans aufteilen, taggen und an Paperless-ngx übergeben."
        }
        Button {
            text: dlg.checking ? "Suche …" : "Nach Updates suchen"
            enabled: !dlg.checking
            Layout.alignment: Qt.AlignHCenter
            onClicked: { dlg.checking = true; dlg.resultText = ""; Backend.checkUpdates() }
        }
        Label {
            visible: dlg.resultText !== ""
            Layout.fillWidth: true
            wrapMode: Text.WordWrap
            horizontalAlignment: Text.AlignHCenter
            textFormat: Text.StyledText
            text: dlg.resultUrl !== "" ? dlg.resultText + " <a href=\"" + dlg.resultUrl + "\">Zum Release</a>" : dlg.resultText
            onLinkActivated: (link) => Qt.openUrlExternally(link)
            color: sx.text
            linkColor: sx.accent
        }
        Label {
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignHCenter
            font.pixelSize: 11
            color: sx.faint
            text: "Lizenz: GPL-3.0-or-later · PDF-Darstellung: MuPDF (AGPL)"
        }
    }
}
