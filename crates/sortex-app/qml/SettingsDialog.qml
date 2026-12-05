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
    width: Math.min(640, Overlay.overlay ? Overlay.overlay.width - 40 : 640)
    footer: DialogButtonBox {
        Button { text: "Speichern"; highlighted: true; DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole }
        Button { text: "Abbrechen"; DialogButtonBox.buttonRole: DialogButtonBox.RejectRole }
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

    contentItem: ScrollView {
        clip: true
        implicitHeight: Math.min(form.implicitHeight, 560)
        contentWidth: availableWidth
        GridLayout {
            id: form
            width: parent.width
            columns: 2
            columnSpacing: 14
            rowSpacing: 10

            Label { text: "Paperless-ngx"; font.weight: Font.DemiBold; color: sx.accent; Layout.columnSpan: 2 }
            Label { text: "Adresse" }
            TextField { id: url; Layout.fillWidth: true; placeholderText: "http://paperless.local:8000"; selectByMouse: true }
            Label { text: "API-Token" }
            ColumnLayout {
                Layout.fillWidth: true
                TextField {
                    id: token
                    Layout.fillWidth: true
                    echoMode: TextInput.Password
                    selectByMouse: true
                    placeholderText: dlg.s.hasToken ? "gespeichert – leer lassen, um ihn zu behalten" : "Token aus Paperless (Profil → API-Token)"
                }
                Label {
                    Layout.fillWidth: true; wrapMode: Text.WordWrap; font.pixelSize: 11; color: sx.muted
                    text: dlg.s.keyringAvailable ? "Der Token liegt im Schlüsselbund des Systems (KWallet), nie in einer Datei."
                                                 : "Schlüsselbund nicht erreichbar: der Token gilt nur bis zum Beenden."
                }
                CheckBox { id: removeToken; text: "Gespeicherten Token entfernen"; visible: dlg.s.hasToken === true }
            }
            Item { width: 1; height: 1 }
            RowLayout {
                Button { text: "Verbindung testen"; onClicked: { dlg.testResult = "Prüfe …"; Backend.testConnection(url.text, token.text) } }
                Label { text: dlg.testResult; color: dlg.testResult === "Prüfe …" ? sx.muted : (dlg.testOk ? sx.ok : sx.error); Layout.fillWidth: true; wrapMode: Text.WordWrap }
            }

            Label { text: "Aufteilen"; font.weight: Font.DemiBold; color: sx.accent; Layout.columnSpan: 2; topPadding: 8 }
            Label { text: "Ausgabeverzeichnis" }
            RowLayout {
                Layout.fillWidth: true
                TextField { id: outDir; Layout.fillWidth: true; selectByMouse: true }
                Button { text: "…"; onClicked: folderDlg.open() }
            }
            Label { text: "Leerseiten-Erkennung" }
            RowLayout {
                Layout.fillWidth: true
                Label { text: "streng"; color: sx.muted; font.pixelSize: 12 }
                Slider { id: blank; from: 1; to: 10; stepSize: 1; snapMode: Slider.SnapAlways; Layout.fillWidth: true }
                Label { text: "großzügig"; color: sx.muted; font.pixelSize: 12 }
                Label { text: Math.round(blank.value); Layout.preferredWidth: 20; color: sx.text }
            }

            Label { text: "Darstellung"; font.weight: Font.DemiBold; color: sx.accent; Layout.columnSpan: 2; topPadding: 8 }
            Label { text: "Farbschema" }
            ComboBox { id: themeBox; model: ["Wie KDE Plasma", "Hell", "Dunkel"]; Layout.preferredWidth: 220 }

            Label { text: "Updates"; font.weight: Font.DemiBold; color: sx.accent; Layout.columnSpan: 2; topPadding: 8 }
            Label { text: "Repository" }
            TextField { id: updateUrl; Layout.fillWidth: true; placeholderText: "https://github.com/besitzer/sortex"; selectByMouse: true }
        }
    }
}
