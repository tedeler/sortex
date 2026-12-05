import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import de.sortex.app

// Module 2: upload a run (or any folder of named PDFs) to Paperless-ngx.
Rectangle {
    id: page
    color: sx.bg

    signal chooseFolder()
    signal askUpload()
    signal openRevert()

    ListModel { id: items }

    function scan(dir) { if (dir !== "") Backend.scanUploadDir(dir) }

    Connections {
        target: Backend
        function onUploadItemsReset(json) {
            const rows = JSON.parse(json)
            items.clear()
            for (let i = 0; i < rows.length; i++) items.append(rows[i])
        }
        function onUploadItemChanged(index, json) {
            if (index < items.count) items.set(index, JSON.parse(json))
        }
    }

    function stateColor(s) {
        if (s === "done") return sx.ok
        if (s === "duplicate") return sx.warn
        if (s === "failed" || s === "invalid") return sx.error
        if (s === "sending" || s === "processing") return sx.accent
        return sx.faint
    }
    function stateText(s) {
        return ({ ready: "bereit", invalid: "Name ungültig", sending: "wird übertragen", processing: "in Verarbeitung",
                  done: "fertig", duplicate: "Duplikat", failed: "Fehler" })[s] || s
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 18
        spacing: 14

        // source
        Rectangle {
            Layout.fillWidth: true
            implicitHeight: srcCol.implicitHeight + 28
            radius: sx.radius
            color: sx.surface
            border.color: sx.border
            ColumnLayout {
                id: srcCol
                anchors.fill: parent
                anchors.margins: 14
                spacing: 10
                Label { text: "Quelle"; font.pixelSize: 13; font.weight: Font.DemiBold; color: sx.muted }
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 10
                    TextField {
                        id: dirField
                        Layout.fillWidth: true
                        text: Backend.uploadDir
                        placeholderText: "Verzeichnis mit PDFs im Schema JJJJ-MM-TT_keyword1_keyword2.pdf"
                        selectByMouse: true
                        onAccepted: page.scan(text)
                        font.family: sx.mono
                    }
                    Button { text: "Ändern …"; onClicked: page.chooseFolder() }
                    Button {
                        text: "Letzter Durchlauf"
                        enabled: Backend.lastRunDir !== "" && !Backend.uploading
                        onClicked: page.scan(Backend.lastRunDir)
                        ToolTip.visible: hovered; ToolTip.text: Backend.lastRunDir
                    }
                    Button { text: "Einlesen"; enabled: !Backend.uploading; onClicked: page.scan(dirField.text) }
                }
                Label {
                    Layout.fillWidth: true
                    wrapMode: Text.WordWrap
                    color: sx.muted
                    font.pixelSize: 12
                    text: "Alle PDFs im Verzeichnis und in Unterverzeichnissen werden eingelesen. Datum und Keywords kommen aus dem Dateinamen, „+“ wird zum Leerzeichen. Jeder Upload bekommt zusätzlich ein eigenes Tag, über das er sich wieder zurücknehmen lässt."
                }
            }
        }

        // warning
        Rectangle {
            Layout.fillWidth: true
            visible: Backend.uploadWarning !== ""
            implicitHeight: warnLabel.implicitHeight + 20
            radius: sx.radius
            color: sx.tint(sx.warn, 0.18)
            border.color: sx.warn
            Label {
                id: warnLabel
                anchors.fill: parent; anchors.margins: 10
                wrapMode: Text.WordWrap
                text: "⚠  " + Backend.uploadWarning
                color: sx.text
            }
        }

        // actions
        RowLayout {
            Layout.fillWidth: true
            spacing: 10
            Label {
                Layout.fillWidth: true
                text: Backend.uploadSummary !== "" ? Backend.uploadSummary : "Noch kein Verzeichnis eingelesen"
                color: sx.text
                font.weight: Font.DemiBold
                elide: Text.ElideRight
            }
            Button {
                text: "Upload zurücknehmen …"
                flat: true
                onClicked: page.openRevert()
            }
            Button {
                text: "Fehlgeschlagene erneut (" + Backend.uploadFailedCount + ")"
                visible: Backend.uploadFailedCount > 0
                enabled: !Backend.uploading
                onClicked: Backend.startUpload(true)
            }
            Button {
                text: Backend.uploading ? "Lädt hoch …" : "Zu Paperless hochladen  (Strg+Enter)"
                highlighted: true
                enabled: !Backend.uploading && items.count > 0 && Backend.connectionState === 1
                onClicked: page.askUpload()
            }
        }
        ProgressBar {
            Layout.fillWidth: true
            visible: Backend.uploading
            from: 0; to: 1
            value: Backend.progress < 0 ? 0 : Backend.progress
            indeterminate: Backend.progress < 0
        }
        Label {
            visible: Backend.connectionState !== 1
            color: sx.error
            text: "Hochladen ist erst möglich, wenn eine Verbindung zu Paperless besteht (siehe Statusleiste und Einstellungen)."
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }

        // list
        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            radius: sx.radius
            color: sx.surface
            border.color: sx.border
            clip: true
            ListView {
                id: list
                anchors.fill: parent
                anchors.margins: 1
                model: items
                clip: true
                ScrollBar.vertical: ScrollBar {}
                header: Rectangle {
                    width: list.width; height: 32; color: sx.surface2
                    RowLayout {
                        anchors.fill: parent; anchors.leftMargin: 14; anchors.rightMargin: 14; spacing: 12
                        Label { text: "Status"; Layout.preferredWidth: 130; color: sx.muted; font.pixelSize: 12; font.weight: Font.DemiBold }
                        Label { text: "Datei"; Layout.fillWidth: true; color: sx.muted; font.pixelSize: 12; font.weight: Font.DemiBold }
                        Label { text: "Datum"; Layout.preferredWidth: 90; color: sx.muted; font.pixelSize: 12; font.weight: Font.DemiBold }
                        Label { text: "Keywords"; Layout.preferredWidth: 260; color: sx.muted; font.pixelSize: 12; font.weight: Font.DemiBold }
                    }
                }
                delegate: Rectangle {
                    id: d
                    required property int index
                    required property string relative
                    required property string date
                    required property string keywords
                    required property string status
                    required property string detail
                    width: list.width
                    height: detail !== "" ? 50 : 38
                    color: index % 2 ? sx.surface : sx.tint(sx.surface2, 0.5)
                    RowLayout {
                        anchors.fill: parent; anchors.leftMargin: 14; anchors.rightMargin: 14; spacing: 12
                        RowLayout {
                            Layout.preferredWidth: 130
                            spacing: 8
                            Rectangle { width: 10; height: 10; radius: 5; color: page.stateColor(d.status) }
                            Label { text: page.stateText(d.status); color: sx.text; font.pixelSize: 13 }
                        }
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 1
                            Label { Layout.fillWidth: true; text: d.relative; elide: Text.ElideMiddle; color: sx.text; font.family: sx.mono; font.pixelSize: 12 }
                            Label { Layout.fillWidth: true; visible: d.detail !== ""; text: d.detail; elide: Text.ElideRight; color: d.status === "failed" || d.status === "invalid" ? sx.error : sx.muted; font.pixelSize: 11 }
                        }
                        Label { Layout.preferredWidth: 90; text: d.date; color: sx.text; font.family: sx.mono; font.pixelSize: 12 }
                        Label { Layout.preferredWidth: 260; text: d.keywords; elide: Text.ElideRight; color: sx.text; font.pixelSize: 12 }
                    }
                }
                Label {
                    anchors.centerIn: parent
                    visible: items.count === 0
                    text: "Keine Dateien – Verzeichnis wählen oder „Letzter Durchlauf“."
                    color: sx.muted
                }
            }
        }
    }
}
