import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
import de.sortex.app

Dialog {
    id: dlg
    title: "Einstellungen"
    modal: true
    Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, sx.dark ? 0.55 : 0.32) }
    anchors.centerIn: Overlay.overlay
    width: Math.min(680, Overlay.overlay ? Overlay.overlay.width - 40 : 680)
    padding: 20
    topPadding: 12
    footer: DialogButtonBox {
        Button { text: "Speichern"; icon.name: "document-save"; DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole }
        Button { text: "Abbrechen"; icon.name: "dialog-cancel"; DialogButtonBox.buttonRole: DialogButtonBox.RejectRole }
    }
    property var s: ({})
    property string testResult: ""
    property bool testOk: false

    signal toast(string kind, string text)

    function load() {
        s = JSON.parse(Backend.settingsJson())
        url.text = s.paperless_url
        token.text = ""
        removeToken.checked = false
        outDir.text = s.output_dir
        blank.value = s.blank_sensitivity
        themeBox.currentIndex = ["system", "light", "dark"].indexOf(s.theme)
        updateUrl.text = s.update_url
        testResult = ""
    }
    onAboutToShow: load()
    onOpened: url.forceActiveFocus()
    onAccepted: {
        const out = {
            paperless_url: url.text.trim(),
            output_dir: outDir.text.trim(),
            blank_sensitivity: Math.round(blank.value),
            theme: ["system", "light", "dark"][themeBox.currentIndex],
            update_url: updateUrl.text.trim(),
            token: token.text,
            removeToken: removeToken.checked
        }
        const err = Backend.saveSettings(JSON.stringify(out))
        if (err !== "") { toast("error", err); open() }
        else toast("info", "Einstellungen gespeichert")
    }

    Connections {
        target: Backend
        function onConnectionTested(ok, text) { dlg.testOk = ok; dlg.testResult = text }
    }
    FolderDialog {
        id: folderDlg
        title: "Standard-Ausgabeverzeichnis"
        onAccepted: outDir.text = Backend.urlToPath(selectedFolder.toString())
    }

    // Laid out like a KDE settings page: right-aligned labels, bold section titles.
    component Section: Label {
        Layout.columnSpan: 2
        Layout.topMargin: 10
        font.bold: true
    }
    component FieldLabel: Label {
        Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
    }

    contentItem: ScrollView {
        clip: true
        implicitHeight: Math.min(form.implicitHeight, 560)
        contentWidth: availableWidth
        GridLayout {
            id: form
            width: parent.width
            columns: 2
            columnSpacing: 12
            rowSpacing: 8

            Section { text: "Paperless-ngx"; Layout.topMargin: 0 }
            FieldLabel { text: "Adresse:" }
            TextField { id: url; Layout.fillWidth: true; placeholderText: "http://paperless.local:8000"; selectByMouse: true }
            FieldLabel { text: "API-Token:"; Layout.alignment: Qt.AlignRight | Qt.AlignTop; Layout.topMargin: 6 }
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 4
                TextField {
                    id: token
                    Layout.fillWidth: true
                    echoMode: TextInput.Password
                    selectByMouse: true
                    placeholderText: dlg.s.hasToken ? "gespeichert – leer lassen, um ihn zu behalten" : "Token aus Paperless (Profil → API-Token)"
                }
                Label {
                    Layout.fillWidth: true; wrapMode: Text.WordWrap
                    font.pointSize: Qt.application.font.pointSize * 0.9; opacity: 0.75
                    text: dlg.s.keyringAvailable ? "Der Token liegt im Schlüsselbund des Systems (KWallet), nie in einer Datei."
                                                 : "Schlüsselbund nicht erreichbar: der Token gilt nur bis zum Beenden."
                }
                CheckBox { id: removeToken; text: "Gespeicherten Token entfernen"; visible: dlg.s.hasToken === true }
            }
            Item { width: 1; height: 1 }
            RowLayout {
                spacing: 10
                Button { text: "Verbindung testen"; icon.name: "network-connect"; onClicked: { dlg.testResult = "Prüfe …"; Backend.testConnection(url.text, token.text) } }
                Label { text: dlg.testResult; color: dlg.testResult === "Prüfe …" ? palette.windowText : (dlg.testOk ? sx.ok : sx.error); Layout.fillWidth: true; wrapMode: Text.WordWrap }
            }

            Section { text: "Aufteilen" }
            FieldLabel { text: "Ausgabeverzeichnis:" }
            RowLayout {
                Layout.fillWidth: true
                TextField { id: outDir; Layout.fillWidth: true; selectByMouse: true }
                Button { icon.name: "document-open-folder"; text: "Auswählen …"; onClicked: folderDlg.open() }
            }
            FieldLabel { text: "Leerseiten-Erkennung:" }
            RowLayout {
                Layout.fillWidth: true
                Label { text: "streng" }
                Slider { id: blank; from: 1; to: 10; stepSize: 1; snapMode: Slider.SnapAlways; Layout.fillWidth: true }
                Label { text: "großzügig" }
                Label { text: Math.round(blank.value); Layout.preferredWidth: 20; horizontalAlignment: Text.AlignRight }
            }

            Section { text: "Darstellung" }
            FieldLabel { text: "Farbschema:" }
            ComboBox { id: themeBox; model: ["Wie das System", "Hell", "Dunkel"]; Layout.preferredWidth: 220 }

            Section { text: "Updates" }
            FieldLabel { text: "Repository:" }
            TextField { id: updateUrl; Layout.fillWidth: true; placeholderText: "https://github.com/tedeler/sortex"; selectByMouse: true }
        }
    }
}
