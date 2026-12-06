import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import de.sortex.app

ApplicationWindow {
    id: win
    width: 1440
    height: 900
    minimumWidth: 980
    minimumHeight: 620
    visible: true
    title: (Backend.projectTitle !== "" ? Backend.projectTitle + (Backend.dirty ? " •" : "") + " – " : "") + "Sortex"
    color: sx.bg
    font.capitalization: Font.MixedCase

    // The desktop style (Breeze) draws the controls in the system colours.
    // Only a forced light/dark scheme overrides the palette; undefined resets a role.
    palette.window: sx.forced ? sx.bg : undefined
    palette.windowText: sx.forced ? sx.text : undefined
    palette.base: sx.forced ? sx.surface : undefined
    palette.alternateBase: sx.forced ? sx.surface2 : undefined
    palette.text: sx.forced ? sx.text : undefined
    palette.button: sx.forced ? sx.surface2 : undefined
    palette.buttonText: sx.forced ? sx.text : undefined
    palette.highlight: sx.forced ? sx.accent : undefined
    palette.highlightedText: sx.forced ? sx.accentText : undefined
    palette.placeholderText: sx.forced ? sx.faint : undefined
    palette.toolTipBase: sx.forced ? sx.surface3 : undefined
    palette.toolTipText: sx.forced ? sx.text : undefined
    palette.mid: sx.forced ? sx.border : undefined

    // colours for the whole UI; other files reach it as "sx" through the context chain
    SxTheme { id: sx; mode: Backend.theme }

    property int mode: 0                 // 0 = Aufteilen, 1 = Upload
    property bool closingConfirmed: false
    property bool restartAfterClose: false   // after an installed update
    // all dialogs are Qt Widgets windows (cpp/nativedialogs.cpp)
    readonly property bool dialogOpen: NativeDialogs.active
    readonly property bool splitKeys: mode === 0 && !table.editing && !table.menuOpen && !dialogOpen && Backend.pageCount > 0
    // single-key commands (F, S, X, …) only while the table has the focus or its menu is open,
    // so they never get in the way of typing elsewhere
    readonly property bool tableKeys: splitKeys && (table.activeFocus || pageMenu.opened || editMenu.opened)

    function toast(kind, text) { toasts.add(kind, text) }

    // ------------------------------------------------------------ backend
    Connections {
        target: Backend
        function onPagesReset() { table.reload(); viewer.page = table.rowData(table.currentRow) }
        function onRowsChanged(json) { table.applyRows(json); viewer.page = table.rowData(table.currentRow) }
        function onMessage(kind, text) { win.toast(kind, text) }
        function onScanDatesNeeded(json) { win.askScanDates("Scan-Datum fehlt", JSON.parse(json)) }
        function onLegacyPdfNeeded(jsonUrl, pdfName) {
            win.toast("info", "Die PDF zum alten Projekt (" + pdfName + ") wurde nicht gefunden. Bitte die Datei auswählen.")
            NativeDialogs.openFile("PDF zum alten Projekt suchen: " + pdfName, win.pdfFilter,
                                   jsonUrl.substring(0, jsonUrl.lastIndexOf("/")), (url) => {
                const err = Backend.importLegacy(jsonUrl, url)
                if (err !== "") win.toast("error", err)
                else { win.mode = 0; table.forceActiveFocus() }
            })
        }
        function onExtractFinished(runDir, count) {
            win.toast("info", count + " Dokumente extrahiert nach " + runDir)
            // check what was written right away
            win.showVerify(Backend.verifyRun(Backend.pathToUrl(runDir)), true)
        }
        // answers for dialogs that are open
        function onConnectionTested(ok, text) { NativeDialogs.connectionTested(ok, text) }
        function onUpdateResult(json) { NativeDialogs.updateResult(json) }
        function onUploadTagsReady(json) { NativeDialogs.uploadTags(json) }
    }
    Connections {
        target: table
        function onCurrentRowChanged() { viewer.page = table.rowData(table.currentRow) }
    }

    Component.onCompleted: {
        Backend.start()
        // files given on the command line (e.g. "Öffnen mit" in Dolphin)
        const raw = Qt.application.arguments.slice(1)
        const args = raw.filter((a, i) => !a.startsWith("-") && !(i > 0 && (raw[i - 1] === "--log-level" || raw[i - 1] === "--log-file")))
        const pdfs = args.filter(a => a.toLowerCase().endsWith(".pdf")).map(a => Backend.pathToUrl(a))
        const json = args.filter(a => a.toLowerCase().endsWith(".json"))
        if (pdfs.length > 0) {
            const err = Backend.loadStacks(pdfs.join("\n"))
            if (err !== "") win.toast("error", err)
        } else if (json.length > 0) {
            const err = Backend.loadProject(Backend.pathToUrl(json[0]))
            if (err !== "") win.toast("error", err)
        } else {
            const info = JSON.parse(Backend.autosaveInfo())
            if (info.exists) win.askRestore(info)
        }
        table.forceActiveFocus()
    }
    onClosing: (close) => {
        if (Backend.dirty && !closingConfirmed) {
            close.accepted = false
            // a cancelled question must not restart later on a plain close
            const restart = win.restartAfterClose
            win.restartAfterClose = false
            win.confirm("Ungesicherte Änderungen",
                           "Die Einteilung ist noch nicht gespeichert oder extrahiert. Trotzdem beenden?\n(Eine automatische Sicherung bleibt erhalten.)",
                           restart ? "Neu starten" : "Beenden",
                           function () { Backend.autosave(); win.closingConfirmed = true; win.restartAfterClose = restart; win.close() })
            return
        }
        if (restartAfterClose) Backend.relaunch()
    }

    Timer { interval: 4000; running: true; repeat: true; onTriggered: Backend.autosave() }
    Timer { interval: 30000; running: true; repeat: true; onTriggered: Backend.checkConnection() }

    // clipboard helper (QML has no direct clipboard API)
    TextEdit { id: clip; visible: false }
    function copyToClipboard(t) { clip.text = t; clip.selectAll(); clip.copy(); win.toast("info", "Kopiert") }
    function clipboardText() { clip.text = ""; clip.paste(); return clip.text }

    // ------------------------------------------------------------ files and dialogs
    // Dialogs are Qt Widgets windows (QFileDialog, QMessageBox, QDialog), see cpp/nativedialogs.cpp.
    // They call back when the user is done; afterwards the table gets the focus again.
    readonly property string pdfFilter: "PDF-Dateien (*.pdf *.PDF)"
    readonly property string jsonFilter: "Sortex-Beschreibung (*.json)"
    function done() { if (win.mode === 0) table.forceActiveFocus() }

    function chooseStacks() {
        NativeDialogs.openFiles("Stapel-Scans laden", pdfFilter, (urls) => {
            const err = Backend.loadStacks(urls.join("\n"))
            if (err !== "") win.toast("error", err)
            else { win.mode = 0; table.forceActiveFocus() }
        })
    }
    function chooseAddStacks() { NativeDialogs.openFiles("Stapel unten anfügen", pdfFilter, (urls) => win.addStacks(urls)) }
    function chooseProject(title, filter) {
        NativeDialogs.openFile(title, filter, "", (url) => {
            const err = Backend.loadProject(url)
            if (err !== "") win.toast("error", err)
            else { win.mode = 0; table.forceActiveFocus() }
        })
    }
    function saveAs() {
        NativeDialogs.saveFile("Beschreibung speichern", jsonFilter, "json", (url) => {
            const err = Backend.saveProject(url)
            if (err !== "") win.toast("error", err)
            win.done()
        })
    }
    function chooseVerifyFolder() {
        NativeDialogs.openFolder("Run-Verzeichnis prüfen (mit run.json)", (url) => win.showVerify(Backend.verifyRun(url), false))
    }
    function chooseUploadFolder() { NativeDialogs.openFolder("Verzeichnis für den Upload", (url) => upload.scan(url)) }

    function confirm(title, text, okText, action) { NativeDialogs.confirm(title, text, okText, () => { action(); win.done() }) }
    function askRestore(info) {
        NativeDialogs.restoreAutosave("Sortex wurde nicht ordentlich beendet. Es gibt eine automatische Sicherung vom "
                                      + info.saved + " (" + info.pages + " Seiten aus " + info.sources + ").", (choice) => {
            if (choice === "restore") {
                const err = Backend.restoreAutosave()
                if (err !== "") win.toast("error", "Wiederherstellen fehlgeschlagen: " + err)
            } else Backend.discardAutosave()
            table.forceActiveFocus()
        })
    }
    function askScanDates(title, entries) {
        NativeDialogs.scanDates(title, entries, (list) => {
            for (let i = 0; i < list.length; i++) {
                const err = Backend.setScanDate(list[i].source, list[i].text)
                if (err !== "") return entries[i].name + ": " + err
            }
            win.done()
            return ""
        })
    }
    function showVerify(json, extracted) {
        NativeDialogs.verifyResult(json, extracted, () => { win.mode = 1; upload.scan(Backend.lastRunDir) })
    }
    function openSettings() {
        NativeDialogs.settings(Backend.settingsJson(),
                               (url, token) => Backend.testConnection(url, token),
                               (out) => {
                                   const err = Backend.saveSettings(JSON.stringify(out))
                                   if (err === "") win.toast("info", "Einstellungen gespeichert")
                                   return err
                               })
    }
    function openAbout() {
        NativeDialogs.about(Backend.version, () => Backend.checkUpdates(), () => Backend.installUpdate(),
                            () => { win.restartAfterClose = true; win.close() })
    }
    function openRevert() {
        NativeDialogs.revertUpload(() => Backend.listUploadTags(), (id, name) => Backend.revertUpload(id, name))
    }
    function showPreview() {
        NativeDialogs.exportPreview(Backend.exportPlan(), () => Backend.extract(), (row) => {
            win.mode = 0; table.filter = "all"; table.currentColumn = 1; table.setCurrent(row, false); table.forceActiveFocus()
        })
    }

    // A forced light/dark scheme also colours the dialogs.
    readonly property var widgetPalette: sx.forced ? ({
        window: sx.bg, windowText: sx.text, base: sx.surface, alternateBase: sx.surface2, text: sx.text,
        button: sx.surface2, buttonText: sx.text, highlight: sx.accent, highlightedText: sx.accentText,
        placeholderText: sx.faint, toolTipBase: sx.surface3, toolTipText: sx.text, mid: sx.border
    }) : ({})
    onWidgetPaletteChanged: NativeDialogs.setPalette(widgetPalette)

    function guardDirty(action) {
        if (Backend.dirty)
            win.confirm("Ungesicherte Änderungen", "Die aktuelle Einteilung ist nicht gespeichert. Verwerfen?", "Verwerfen", action)
        else action()
    }
    function loadStacks() { guardDirty(() => win.chooseStacks()) }
    // further stacks are appended below the loaded ones
    function addStacks(urls) {
        const err = Backend.addStacks(urls.join("\n"))
        if (err !== "") win.toast("error", err)
        else { win.mode = 0; table.forceActiveFocus() }
    }
    // back to the state after program start: no project, splitting view, all pages shown, whole page
    function closeProject() {
        guardDirty(() => {
            Backend.closeProject()
            if (Backend.pageCount > 0) return   // refused (still extracting)
            win.mode = 0
            table.resetView()
            viewer.fit()
            table.forceActiveFocus()
        })
    }
    function openProject() { guardDirty(() => win.chooseProject("Beschreibung (JSON) laden", "Sortex-Beschreibung oder Visual-PDF-Splitter-Projekt (*.json)")) }
    function importLegacy() { guardDirty(() => win.chooseProject("Projekt des Visual PDF Splitter importieren", "Visual-PDF-Splitter-Projekt (*.json)")) }
    function save() {
        if (Backend.pageCount === 0) return
        if (Backend.currentSavePath() === "") win.saveAs()
        else { const e = Backend.saveProject(""); if (e !== "") win.toast("error", e) }
    }
    function extract() {
        if (Backend.pageCount === 0) return
        if (!Backend.canExport) {
            win.toast("error", "Noch nicht vollständig: " + Backend.exportHint)
            const r = Backend.firstProblemRow()
            if (r >= 0) { win.mode = 0; table.currentColumn = table.rowData(r).date === "" ? 1 : 2; table.setCurrent(r, false); table.forceActiveFocus() }
            else if (Backend.exportHint.indexOf("Scan-Datum") >= 0) win.askScanDates("Scan-Datum fehlt", JSON.parse(Backend.sourcesJson()).filter(s => s.scanDate === "").map(s => ({source: s.source, name: s.name, suggestion: ""})))
            return
        }
        win.showPreview()
    }
    function openRecent(path) {
        win.guardDirty(() => {
            const err = Backend.loadProject(Backend.pathToUrl(path))
            if (err !== "") win.toast("error", err)
            else { win.mode = 0; table.forceActiveFocus() }
        })
    }
    function openRepository() {
        const url = JSON.parse(Backend.settingsJson()).update_url
        if (!url || url.indexOf("OWNER") >= 0) {
            win.toast("info", "Bitte zuerst in den Einstellungen die Update-Adresse (Repository) eintragen.")
            win.openSettings()
            return
        }
        Qt.openUrlExternally(url)
    }
    function startUpload() {
        if (Backend.uploadWarning !== "")
            win.confirm("Schon hochgeladen", Backend.uploadWarning + "\n\nTrotzdem noch einmal hochladen? Paperless lehnt identische Dateien als Duplikat ab.",
                           "Hochladen", () => Backend.startUpload(false))
        else Backend.startUpload(false)
    }

    // ------------------------------------------------------------ actions
    // Shortcuts live on the actions, so menus show them right-aligned like any KDE application.
    Action { id: aLoad; text: "Stapel laden …"; shortcut: "Ctrl+O"; enabled: !win.dialogOpen; onTriggered: win.loadStacks() }
    Action { id: aAddStacks; text: "Stapel unten anfügen …"; shortcut: "Ctrl+Alt+O"; enabled: !win.dialogOpen && Backend.pageCount > 0; onTriggered: win.chooseAddStacks() }
    Action { id: aOpen; text: "Beschreibung laden …"; shortcut: "Ctrl+Shift+O"; enabled: !win.dialogOpen; onTriggered: win.openProject() }
    Action { id: aImportLegacy; text: "Visual-PDF-Splitter-Projekt importieren …"; enabled: !win.dialogOpen; onTriggered: win.importLegacy() }
    Action { id: aSave; text: "Speichern"; shortcut: "Ctrl+S"; enabled: Backend.pageCount > 0 && !win.dialogOpen; onTriggered: win.save() }
    Action { id: aSaveAs; text: "Speichern unter …"; shortcut: "Ctrl+Shift+S"; enabled: Backend.pageCount > 0 && !win.dialogOpen; onTriggered: win.saveAs() }
    Action { id: aClose; text: "Schließen"; shortcut: "Ctrl+W"; enabled: Backend.pageCount > 0 && !Backend.busy && !win.dialogOpen; onTriggered: win.closeProject() }
    Action { id: aExtract; text: "Extrahieren"; shortcut: "Ctrl+E"; enabled: Backend.pageCount > 0 && !Backend.busy && !win.dialogOpen; onTriggered: win.extract() }
    Action { id: aVerify; text: "Export prüfen …"; enabled: !win.dialogOpen; onTriggered: win.chooseVerifyFolder() }
    Action { id: aClearRecent; text: "Liste leeren"; enabled: recentList.length > 0; onTriggered: Backend.clearRecentFiles() }
    Action { id: aMoveUp; text: "Nach oben verschieben"; shortcut: "Alt+Up"; enabled: win.tableKeys; onTriggered: table.moveSelection(-1) }
    Action { id: aMoveDown; text: "Nach unten verschieben"; shortcut: "Alt+Down"; enabled: win.tableKeys; onTriggered: table.moveSelection(1) }
    Action { id: aFilterAll; text: "Alle Seiten"; shortcut: "Ctrl+Alt+1"; checkable: true; checked: table.filter === "all"; enabled: win.mode === 0 && !win.dialogOpen; onTriggered: table.setFilter("all") }
    Action { id: aFilterOut; text: "Nur Ausgabe"; shortcut: "Ctrl+Alt+2"; checkable: true; checked: table.filter === "output"; enabled: win.mode === 0 && !win.dialogOpen; onTriggered: table.setFilter("output") }
    Action { id: aFilterDel; text: "Nur gelöschte"; shortcut: "Ctrl+Alt+3"; checkable: true; checked: table.filter === "deleted"; enabled: win.mode === 0 && !win.dialogOpen; onTriggered: table.setFilter("deleted") }
    Action { id: aFilterFirst; text: "Nur erste Seiten"; shortcut: "Ctrl+Alt+4"; checkable: true; checked: table.filter === "first"; enabled: win.mode === 0 && !win.dialogOpen; onTriggered: table.setFilter("first") }
    Action { id: aRepo; text: "Repository im Browser öffnen"; onTriggered: win.openRepository() }
    readonly property var recentList: JSON.parse(Backend.recentFiles === "" ? "[]" : Backend.recentFiles)
    Action { id: aQuit; text: "Beenden"; shortcut: "Ctrl+Q"; onTriggered: win.close() }
    Action { id: aUndo; text: "Rückgängig"; shortcut: "Ctrl+Z"; enabled: Backend.canUndo && !table.editing && !win.dialogOpen; onTriggered: Backend.undo() }
    Action { id: aRedo; text: "Wiederholen"; shortcut: "Ctrl+Y"; enabled: Backend.canRedo && !table.editing && !win.dialogOpen; onTriggered: Backend.redo() }
    Shortcut { sequence: "Ctrl+Shift+Z"; enabled: aRedo.enabled; onActivated: Backend.redo() }
    Action { id: aCopy; text: "Kopieren"; shortcut: "Ctrl+C"; enabled: win.splitKeys; onTriggered: table.copyCell() }
    Action { id: aPaste; text: "Einfügen"; shortcut: "Ctrl+V"; enabled: win.splitKeys; onTriggered: table.pasteCell(win.clipboardText()) }
    Action { id: aClear; text: "Zellen leeren"; shortcut: "Del"; enabled: win.tableKeys; onTriggered: table.clearCells() }
    Action { id: aFirst; text: "Erste Seite"; shortcut: "F"; enabled: win.tableKeys; onTriggered: table.setCategory("first") }
    Action { id: aFollow; text: "Folgeseite"; shortcut: "S"; enabled: win.tableKeys; onTriggered: table.setCategory("follow") }
    Action { id: aDelete; text: "Löschen"; shortcut: "X"; enabled: win.tableKeys; onTriggered: table.setCategory("delete") }
    Action { id: aRotR; text: "Rechts drehen"; shortcut: "R"; enabled: win.tableKeys; onTriggered: table.rotate(90) }
    Action { id: aRotL; text: "Links drehen"; shortcut: "Shift+R"; enabled: win.tableKeys; onTriggered: table.rotate(-90) }
    Action { id: aAccept; text: "Vorgeschlagene Drehung übernehmen"; shortcut: "D"; enabled: win.tableKeys; onTriggered: table.acceptRotation() }
    Action { id: aAcceptAll; text: "Alle Drehvorschläge übernehmen"; shortcut: "Ctrl+D"; enabled: win.splitKeys
             onTriggered: { const n = Backend.acceptAllRotations(); win.toast("info", n + " Drehvorschläge übernommen") } }
    Action { id: aNext; text: "Nächste unvollständige Seite"; shortcut: "N"; enabled: win.tableKeys; onTriggered: table.nextIncomplete() }
    Action { id: aStackUp; text: "Stapel nach oben"; shortcut: "Ctrl+Alt+Up"; enabled: win.splitKeys
             onTriggered: table.moveStack(table.rowData(table.currentRow).source, -1) }
    Action { id: aStackDown; text: "Stapel nach unten"; shortcut: "Ctrl+Alt+Down"; enabled: win.splitKeys
             onTriggered: table.moveStack(table.rowData(table.currentRow).source, 1) }
    Action { id: aStackCollapse; text: "Stapel einklappen"; shortcut: "Ctrl+Alt+Left"; enabled: win.splitKeys; onTriggered: table.collapseCurrent(true) }
    Action { id: aStackExpand; text: "Stapel ausklappen"; shortcut: "Ctrl+Alt+Right"; enabled: win.splitKeys; onTriggered: table.collapseCurrent(false) }
    Action { id: aStackCollapseAll; text: "Alle Stapel einklappen"; enabled: win.mode === 0 && Backend.pageCount > 0 && !win.dialogOpen; onTriggered: table.collapseAll(true) }
    Action { id: aStackExpandAll; text: "Alle Stapel ausklappen"; enabled: win.mode === 0 && Backend.pageCount > 0 && !win.dialogOpen; onTriggered: table.collapseAll(false) }
    Action { id: aScanDate; text: "Scan-Datum ändern …"; enabled: Backend.pageCount > 0 && !win.dialogOpen
             onTriggered: win.askScanDates("Scan-Datum ändern", JSON.parse(Backend.sourcesJson()).map(s => ({source: s.source, name: s.name, suggestion: s.scanDate}))) }
    Action { id: aModeSplit; text: "Aufteilen und Taggen"; shortcut: "Ctrl+1"; onTriggered: { win.mode = 0; table.forceActiveFocus() } }
    Action { id: aModeUpload; text: "Upload"; shortcut: "Ctrl+2"; onTriggered: win.mode = 1 }
    Action { id: aZoomIn; text: "Vergrößern"; shortcut: "Ctrl++"; enabled: win.mode === 0; onTriggered: viewer.zoomBy(1.25) }
    Shortcut { sequence: "Ctrl+="; enabled: win.mode === 0; onActivated: viewer.zoomBy(1.25) }
    Action { id: aZoomOut; text: "Verkleinern"; shortcut: "Ctrl+-"; enabled: win.mode === 0; onTriggered: viewer.zoomBy(1 / 1.25) }
    Action { id: aFit; text: "Ganze Seite"; shortcut: "Ctrl+0"; enabled: win.mode === 0; onTriggered: viewer.fit() }
    Shortcut { sequence: "Ctrl+Shift+Left"; enabled: win.mode === 0; onActivated: viewer.pan(-120, 0) }
    Shortcut { sequence: "Ctrl+Shift+Right"; enabled: win.mode === 0; onActivated: viewer.pan(120, 0) }
    Shortcut { sequence: "Ctrl+Shift+Up"; enabled: win.mode === 0; onActivated: viewer.pan(0, -120) }
    Shortcut { sequence: "Ctrl+Shift+Down"; enabled: win.mode === 0; onActivated: viewer.pan(0, 120) }
    Action { id: aUploadFolder; text: "Verzeichnis wählen …"; shortcut: "Ctrl+Shift+L"; enabled: !Backend.uploading && !win.dialogOpen
             onTriggered: { win.mode = 1; win.chooseUploadFolder() } }
    Action { id: aUploadLast; text: "Letzten Durchlauf laden"; shortcut: "Ctrl+L"; enabled: Backend.lastRunDir !== "" && !Backend.uploading && !win.dialogOpen
             onTriggered: { win.mode = 1; upload.scan(Backend.lastRunDir) } }
    Action { id: aUpload; text: "Hochladen"; shortcut: "Ctrl+Return"; enabled: win.mode === 1 && !Backend.uploading && Backend.connectionState === 1 && !win.dialogOpen
             onTriggered: win.startUpload() }
    Shortcut { sequence: "Ctrl+Enter"; enabled: aUpload.enabled; onActivated: win.startUpload() }
    Action { id: aRetry; text: "Fehlgeschlagene erneut hochladen"; enabled: Backend.uploadFailedCount > 0 && !Backend.uploading; onTriggered: Backend.startUpload(true) }
    Action { id: aRevert; text: "Upload zurücknehmen …"; shortcut: "Ctrl+Shift+Del"; enabled: !win.dialogOpen; onTriggered: win.openRevert() }
    Action { id: aSettings; text: "Einstellungen …"; shortcut: "Ctrl+,"; enabled: !win.dialogOpen; onTriggered: win.openSettings() }
    Action { id: aShortcuts; text: "Tastenkürzel"; shortcut: "F1"; enabled: !win.dialogOpen; onTriggered: NativeDialogs.shortcuts() }
    Action { id: aAbout; text: "Über Sortex"; enabled: !win.dialogOpen; onTriggered: win.openAbout() }

    menuBar: MenuBar {
        Menu {
            title: "&Datei"
            width: 400
            MenuItem { action: aLoad }
            MenuItem { action: aAddStacks }
            MenuItem { action: aOpen }
            Menu {
                id: recentMenu
                title: "Zuletzt geöffnet"
                width: 600
                enabled: win.recentList.length > 0
                Instantiator {
                    model: win.recentList
                    delegate: MenuItem {
                        required property string modelData
                        required property int index
                        text: (index < 9 ? "&" + (index + 1) + "  " : "") + modelData
                        onTriggered: win.openRecent(modelData)
                    }
                    onObjectAdded: (index, object) => recentMenu.insertItem(index, object)
                    onObjectRemoved: (index, object) => recentMenu.removeItem(object)
                }
                MenuSeparator {}
                MenuItem { action: aClearRecent }
            }
            MenuItem { action: aImportLegacy }
            MenuSeparator {}
            MenuItem { action: aSave }
            MenuItem { action: aSaveAs }
            MenuItem { action: aClose }
            MenuSeparator {}
            MenuItem { action: aExtract }
            MenuItem { action: aVerify }
            MenuSeparator {}
            MenuItem { action: aQuit }
        }
        Menu {
            id: editMenu
            title: "&Bearbeiten"
            width: 400
            MenuItem { action: aUndo }
            MenuItem { action: aRedo }
            MenuSeparator {}
            MenuItem { action: aCopy }
            MenuItem { action: aPaste }
            MenuItem { action: aClear }
        }
        Menu {
            id: pageMenu
            title: "&Seite"
            width: 400
            MenuItem { action: aFirst }
            MenuItem { action: aFollow }
            MenuItem { action: aDelete }
            MenuSeparator {}
            MenuItem { action: aRotR }
            MenuItem { action: aRotL }
            MenuItem { action: aAccept }
            MenuItem { action: aAcceptAll }
            MenuSeparator {}
            MenuItem { action: aNext }
            MenuItem { action: aMoveUp }
            MenuItem { action: aMoveDown }
            MenuItem { action: aStackUp }
            MenuItem { action: aStackDown }
            MenuSeparator {}
            MenuItem { action: aStackCollapse }
            MenuItem { action: aStackExpand }
            MenuItem { action: aStackCollapseAll }
            MenuItem { action: aStackExpandAll }
            MenuSeparator {}
            MenuItem { action: aScanDate }
        }
        Menu {
            title: "&Ansicht"
            width: 400
            MenuItem { action: aModeSplit }
            MenuItem { action: aModeUpload }
            MenuSeparator {}
            MenuItem { action: aFilterAll }
            MenuItem { action: aFilterOut }
            MenuItem { action: aFilterDel }
            MenuItem { action: aFilterFirst }
            MenuSeparator {}
            MenuItem { action: aZoomIn }
            MenuItem { action: aZoomOut }
            MenuItem { action: aFit }
        }
        Menu {
            title: "&Upload"
            width: 400
            MenuItem { action: aUploadFolder }
            MenuItem { action: aUploadLast }
            MenuItem { action: aUpload }
            MenuItem { action: aRetry }
            MenuSeparator {}
            MenuItem { action: aRevert }
        }
        Menu {
            title: "&Hilfe"
            width: 400
            MenuItem { action: aSettings }
            MenuSeparator {}
            MenuItem { action: aShortcuts }
            MenuItem { action: aRepo }
            MenuItem { action: aAbout }
        }
    }

    header: ToolBar {
        implicitHeight: 56
        Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: sx.border }
        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 14
            anchors.rightMargin: 10
            spacing: 8
            Image { source: "../assets/sortex.svg"; sourceSize.width: 30; sourceSize.height: 30 }
            Label { text: "Sortex"; font.pixelSize: 18; font.weight: Font.DemiBold; color: sx.text }
            Item { width: 14 }
            // mode switch: two exclusive tool buttons of the desktop style
            ToolButton {
                text: "Aufteilen und Taggen"; icon.name: "edit-cut"
                checked: win.mode === 0
                onClicked: { win.mode = 0; table.forceActiveFocus() }
                ToolTip.visible: hovered; ToolTip.delay: 700; ToolTip.text: "Strg+1"
            }
            ToolButton {
                text: "Upload"; icon.name: "cloud-upload"
                checked: win.mode === 1
                onClicked: win.mode = 1
                ToolTip.visible: hovered; ToolTip.delay: 700; ToolTip.text: "Strg+2"
            }
            Label {
                Layout.fillWidth: true
                Layout.leftMargin: 10
                text: Backend.projectTitle
                color: sx.muted
                elide: Text.ElideMiddle
            }
            ToolButton { action: aLoad; text: "Stapel laden"; icon.name: "document-open"; visible: win.mode === 0; ToolTip.visible: hovered; ToolTip.text: "Strg+O" }
            ToolButton { action: aSave; text: "Speichern"; icon.name: "document-save"; visible: win.mode === 0; ToolTip.visible: hovered; ToolTip.text: "Strg+S" }
            ToolButton { action: aClose; text: "Schließen"; icon.name: "document-close"; visible: win.mode === 0; ToolTip.visible: hovered; ToolTip.text: "Projekt schließen (Strg+W)" }
            ToolButton { action: aUndo; text: "↶"; font.pixelSize: 18; visible: win.mode === 0; ToolTip.visible: hovered; ToolTip.text: "Rückgängig (Strg+Z)" }
            ToolButton { action: aRedo; text: "↷"; font.pixelSize: 18; visible: win.mode === 0; ToolTip.visible: hovered; ToolTip.text: "Wiederholen (Strg+Y)" }
            Button {
                visible: win.mode === 0
                text: "Extrahieren"
                icon.name: "document-export"
                highlighted: Backend.canExport
                enabled: Backend.pageCount > 0 && !Backend.busy
                onClicked: win.extract()
                ToolTip.visible: hovered
                ToolTip.text: Backend.canExport ? "Strg+E" : Backend.exportHint
            }
        }
    }

    footer: Rectangle {
        implicitHeight: 32
        color: sx.surface2
        Rectangle { anchors.top: parent.top; width: parent.width; height: 1; color: sx.border }
        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 12
            anchors.rightMargin: 12
            spacing: 16
            Rectangle {
                width: 10; height: 10; radius: 5
                color: Backend.connectionState === 1 ? sx.ok : (Backend.connectionState === 2 ? sx.error : sx.faint)
            }
            Label {
                text: Backend.connectionText
                color: sx.text
                font.pixelSize: 12
                TapHandler { onTapped: Backend.connectionState === 1 ? Backend.checkConnection() : win.openSettings() }
            }
            Item { Layout.fillWidth: true }
            Label {
                visible: Backend.pageCount > 0 && win.mode === 0
                font.pixelSize: 12
                color: sx.muted
                text: Backend.pageCount + " Seiten · " + Backend.documentCount + " Dokumente · "
                      + Backend.deletedCount + " gelöscht"
                      + (Backend.incompleteCount > 0 ? " · " : "")
            }
            Label {
                visible: Backend.pageCount > 0 && win.mode === 0 && Backend.incompleteCount > 0
                font.pixelSize: 12
                color: sx.error
                text: Backend.incompleteCount + " unvollständig (N)"
            }
            Label {
                visible: Backend.pageCount > 0 && Backend.analysedCount < Backend.pageCount
                font.pixelSize: 12
                color: sx.accent
                text: "Analyse " + Backend.analysedCount + "/" + Backend.pageCount
            }
            ProgressBar {
                visible: Backend.busy
                Layout.preferredWidth: 140
                from: 0; to: 1
                value: Backend.progress < 0 ? 0 : Backend.progress
                indeterminate: Backend.progress < 0
            }
            Label { visible: Backend.busy; text: Backend.busyText; font.pixelSize: 12; color: sx.accent }
        }
    }

    // ------------------------------------------------------------ content
    StackLayout {
        anchors.fill: parent
        currentIndex: win.mode

        SplitView {
            id: split
            orientation: Qt.Horizontal
            handle: Rectangle {
                implicitWidth: 6
                color: SplitHandle.pressed ? sx.accent : (SplitHandle.hovered ? sx.border : sx.surface2)
            }
            PageTable {
                id: table
                SplitView.preferredWidth: Math.max(560, win.width * 0.46)
                SplitView.minimumWidth: 460
                focus: true
                onRequestLoad: win.loadStacks()
                onToast: (kind, text) => win.toast(kind, text)
                onAskNewKeywords: (rows, text, words) => NativeDialogs.newKeywords(words, (create) => {
                    if (create) { Backend.confirmKeywords(text); table.finishKeywords(rows, text) }
                })
                onCopyText: (t) => win.copyToClipboard(t)
                onZoomRequested: (f) => viewer.zoomBy(f)
            }
            PageViewer {
                id: viewer
                SplitView.fillWidth: true
                SplitView.minimumWidth: 300
            }
        }

        UploadPage {
            id: upload
            onChooseFolder: win.chooseUploadFolder()
            onAskUpload: win.startUpload()
            onOpenRevert: win.openRevert()
        }
    }

    DropArea {
        anchors.fill: parent
        keys: ["text/uri-list"]
        onDropped: (drop) => {
            const pdfs = drop.urls.map(u => u.toString()).filter(u => u.toLowerCase().endsWith(".pdf"))
            if (pdfs.length === 0) return
            if (Backend.pageCount > 0) { win.addStacks(pdfs); return }
            win.guardDirty(() => {
                const err = Backend.loadStacks(pdfs.join("\n"))
                if (err !== "") win.toast("error", err); else { win.mode = 0; table.forceActiveFocus() }
            })
        }
    }

    // ------------------------------------------------------------ toasts
    Column {
        id: toasts
        z: 100
        anchors.bottom: parent.bottom
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottomMargin: 20
        spacing: 8
        ListModel { id: toastModel }
        property int nextId: 0
        function add(kind, text) {
            toastModel.append({ kind: kind, text: text, tid: nextId++ })
            if (toastModel.count > 4) toastModel.remove(0)
        }
        function drop(tid) {
            for (let i = 0; i < toastModel.count; i++)
                if (toastModel.get(i).tid === tid) { toastModel.remove(i); return }
        }
        Repeater {
            model: toastModel
            delegate: Rectangle {
                id: t
                required property string kind
                required property string text
                required property int tid
                anchors.horizontalCenter: parent.horizontalCenter
                width: Math.min(msg.implicitWidth + 36, win.width - 80)
                height: msg.implicitHeight + 20
                radius: 8
                color: sx.dark ? "#2b3440" : "#26303c"
                border.color: kind === "error" ? sx.error : (kind === "warning" ? sx.warn : "transparent")
                border.width: 2
                Label {
                    id: msg
                    anchors.centerIn: parent
                    width: Math.min(implicitWidth, win.width - 116)
                    wrapMode: Text.WordWrap
                    text: t.text
                    color: "#f2f5f8"
                }
                Timer {
                    interval: t.kind === "error" ? 9000 : 4500
                    running: true
                    onTriggered: toasts.drop(t.tid)
                }
                TapHandler { onTapped: toasts.drop(t.tid) }
            }
        }
    }
}
