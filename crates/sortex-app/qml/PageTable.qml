import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import de.sortex.app

// The page table: one row per scanned page, Excel-like keyboard handling.
FocusScope {
    id: table

    property alias model: pageModel
    property int currentRow: -1
    property int anchorRow: -1
    property int currentColumn: 1          // 0 = page, 1 = date, 2 = keywords
    property bool editing: false
    readonly property int colNum: 84
    readonly property int colThumb: 84
    readonly property int colDate: 122

    signal requestLoad()
    signal toast(string kind, string text)
    signal askNewKeywords(var rows, string text, var words)
    signal copyText(string text)
    signal pasteRequested()

    ListModel { id: pageModel }

    function rowData(i) { return i >= 0 && i < pageModel.count ? pageModel.get(i) : null }

    function reload() {
        const rows = JSON.parse(Backend.pagesJson())
        pageModel.clear()
        for (let i = 0; i < rows.length; i++)
            pageModel.append(rows[i])
        if (pageModel.count === 0) {
            currentRow = -1; anchorRow = -1
        } else if (currentRow < 0 || currentRow >= pageModel.count) {
            setCurrent(0, false)
        }
    }
    function applyRows(json) {
        const rows = JSON.parse(json)
        for (let i = 0; i < rows.length; i++)
            if (rows[i].row < pageModel.count)
                pageModel.set(rows[i].row, rows[i])
    }

    function selectedRows() {
        if (currentRow < 0) return []
        const a = anchorRow < 0 ? currentRow : anchorRow
        const lo = Math.min(a, currentRow), hi = Math.max(a, currentRow)
        const out = []
        for (let i = lo; i <= hi; i++) out.push(i)
        return out
    }
    function selectedJson() { return JSON.stringify(selectedRows()) }
    function isSelected(i) {
        if (currentRow < 0) return false
        const a = anchorRow < 0 ? currentRow : anchorRow
        return i >= Math.min(a, currentRow) && i <= Math.max(a, currentRow)
    }

    function setCurrent(row, extend) {
        if (pageModel.count === 0) return
        row = Math.max(0, Math.min(pageModel.count - 1, row))
        if (!extend) anchorRow = row
        currentRow = row
        list.positionViewAtIndex(row, ListView.Contain)
    }
    function clickRow(row, col, modifiers) {
        if (editing) commitOrCancel()
        currentColumn = col
        setCurrent(row, (modifiers & Qt.ShiftModifier) !== 0)
        table.forceActiveFocus()
    }
    function step(dir, skipDeleted, extend) {
        if (currentRow < 0) { setCurrent(0, false); return }
        setCurrent(Backend.step(currentRow, dir, skipDeleted), extend)
    }
    function jumpBy(n) {
        setCurrent(currentRow + n, false)
    }

    // --- commands (also used by the menu actions)
    function setCategory(cat) {
        if (currentRow < 0) return
        Backend.setCategory(selectedJson(), cat)
    }
    function rotate(delta) { if (currentRow >= 0) Backend.rotate(selectedJson(), delta) }
    function acceptRotation() { if (currentRow >= 0) Backend.acceptRotation(selectedJson()) }
    function nextIncomplete() {
        const r = Backend.nextIncomplete(currentRow)
        if (r < 0) { toast("info", "Alle ersten Seiten sind vollständig."); return }
        currentColumn = rowData(r).date === "" ? 1 : 2
        setCurrent(r, false)
    }
    function copyCell() {
        if (currentRow < 0) return
        copyText(Backend.cellText(currentRow, currentColumn))
    }
    function pasteCell(text) {
        if (currentRow < 0) return
        const err = Backend.pasteCells(selectedJson(), currentColumn, text)
        if (err !== "") toast("error", err)
    }
    function clearCells() {
        if (currentRow < 0) return
        Backend.clearCells(selectedJson(), currentColumn)
    }

    // --- editing
    function startEdit() {
        if (currentRow < 0 || editing) return
        const d = rowData(currentRow)
        if (d.category !== "first") {
            toast("info", "Datum und Keywords gibt es nur auf ersten Seiten (F).")
            return
        }
        if (currentColumn === 0) currentColumn = 1
        anchorRow = currentRow
        list.positionViewAtIndex(currentRow, ListView.Contain)
        editing = true
    }
    function endEdit() {
        editing = false
        table.forceActiveFocus()
    }
    function commitOrCancel() { editing = false }

    function commitDate(text, moveNext) {
        const err = Backend.setDate(JSON.stringify([currentRow]), text)
        if (err !== "") { toast("error", err); return false }
        endEdit()
        if (moveNext) { currentColumn = 2; startEdit() }
        return true
    }
    function commitKeywords(text, moveNext) {
        const words = JSON.parse(Backend.newKeywords(text))
        if (words.length > 0) {
            askNewKeywords([currentRow], text, words)
            return false
        }
        return finishKeywords([currentRow], text)
    }
    function finishKeywords(rows, text) {
        const err = Backend.setKeywords(JSON.stringify(rows), text)
        if (err !== "") { toast("error", err); return false }
        endEdit()
        return true
    }

    Keys.onPressed: (event) => {
        if (editing || pageModel.count === 0) return
        const shift = (event.modifiers & Qt.ShiftModifier) !== 0
        const ctrl = (event.modifiers & Qt.ControlModifier) !== 0
        const alt = (event.modifiers & Qt.AltModifier) !== 0
        if (alt) return
        switch (event.key) {
        case Qt.Key_Down: step(1, !ctrl, shift); break
        case Qt.Key_Up: step(-1, !ctrl, shift); break
        case Qt.Key_PageDown: jumpBy(8); break
        case Qt.Key_PageUp: jumpBy(-8); break
        case Qt.Key_Home: setCurrent(0, shift); break
        case Qt.Key_End: setCurrent(pageModel.count - 1, shift); break
        case Qt.Key_Left: currentColumn = Math.max(0, currentColumn - 1); break
        case Qt.Key_Right: currentColumn = Math.min(2, currentColumn + 1); break
        case Qt.Key_Tab: currentColumn = Math.min(2, currentColumn + 1); break
        case Qt.Key_Backtab: currentColumn = Math.max(0, currentColumn - 1); break
        case Qt.Key_Return:
        case Qt.Key_Enter:
        case Qt.Key_F2: startEdit(); break
        case Qt.Key_Delete:
        case Qt.Key_Backspace: clearCells(); break
        // single-key commands (also in the "Seite" menu)
        case Qt.Key_F: if (ctrl) return; setCategory("first"); break
        case Qt.Key_S: if (ctrl) return; setCategory("follow"); break
        case Qt.Key_X: if (ctrl) return; setCategory("delete"); break
        case Qt.Key_R: if (ctrl) return; rotate(shift ? -90 : 90); break
        case Qt.Key_D: if (ctrl) return; acceptRotation(); break
        case Qt.Key_N: if (ctrl) return; nextIncomplete(); break
        default: return
        }
        event.accepted = true
    }

    // --- date editor (lives inside the current row)
    property Component dateEditor: Component {
        Item {
            id: de
            property var suggestions: JSON.parse(Backend.dateSuggestions(table.currentRow))
            property int highlighted: field.text === "" && suggestions.length > 0 ? 0 : -1
            TextField {
                id: field
                anchors.fill: parent
                anchors.margins: 4
                font.family: sx.mono
                font.pixelSize: 14
                placeholderText: "TT.MM.JJJJ"
                text: table.rowData(table.currentRow) ? table.rowData(table.currentRow).date : ""
                Component.onCompleted: { forceActiveFocus(); selectAll(); if (de.suggestions.length > 0) pop.open() }
                onTextEdited: de.highlighted = -1
                Keys.onPressed: (event) => {
                    if (event.key === Qt.Key_Down && de.suggestions.length > 0) {
                        if (!pop.opened) pop.open()
                        de.highlighted = Math.min(de.suggestions.length - 1, de.highlighted + 1); event.accepted = true
                    } else if (event.key === Qt.Key_Up && de.suggestions.length > 0) {
                        de.highlighted = Math.max(-1, de.highlighted - 1); event.accepted = true
                    } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter || event.key === Qt.Key_Tab) {
                        const t = de.highlighted >= 0 ? de.suggestions[de.highlighted] : text
                        table.commitDate(t, event.key === Qt.Key_Tab)
                        event.accepted = true
                    } else if (event.key === Qt.Key_Escape) {
                        table.endEdit(); event.accepted = true
                    }
                }
                onActiveFocusChanged: if (!activeFocus && table.editing && !pop.activeFocus) Qt.callLater(() => { if (table.editing && !field.activeFocus) table.endEdit() })
            }
            Popup {
                id: pop
                y: de.height
                width: Math.max(de.width, 190)
                padding: 4
                closePolicy: Popup.NoAutoClose
                visible: table.editing && de.suggestions.length > 0
                background: Rectangle { color: sx.surface; border.color: sx.border; radius: 6 }
                contentItem: Column {
                    Label { text: "Gefunden auf der Seite"; color: sx.muted; font.pixelSize: 11; padding: 4 }
                    Repeater {
                        model: de.suggestions
                        delegate: Rectangle {
                            required property string modelData
                            required property int index
                            width: pop.width - 8; height: 28; radius: 4
                            color: index === de.highlighted ? sx.tint(sx.accent, 0.25) : "transparent"
                            Label { anchors.verticalCenter: parent.verticalCenter; x: 8; text: parent.modelData; font.family: sx.mono; color: sx.text }
                            TapHandler { onTapped: table.commitDate(parent.modelData, false) }
                        }
                    }
                }
            }
        }
    }

    // --- keyword editor with completion
    property Component keywordEditor: Component {
        Item {
            id: ke
            property var completions: []
            property int highlighted: -1
            function currentToken() {
                const t = field.text.substring(0, field.cursorPosition)
                const i = t.lastIndexOf(",")
                return t.substring(i + 1).trim()
            }
            function update() {
                const tok = currentToken()
                completions = tok.length > 0 ? JSON.parse(Backend.keywordSuggestions(tok, field.text)) : []
                highlighted = -1
            }
            function complete(word) {
                const before = field.text.substring(0, field.cursorPosition)
                const after = field.text.substring(field.cursorPosition)
                const i = before.lastIndexOf(",")
                const head = i >= 0 ? before.substring(0, i + 1) + " " : ""
                const rest = after.indexOf(",") >= 0 ? after.substring(after.indexOf(",")) : ""
                field.text = head + word + ", " + rest.replace(/^,\s*/, "")
                field.cursorPosition = (head + word + ", ").length
                completions = []; highlighted = -1
            }
            TextField {
                id: field
                anchors.fill: parent
                anchors.margins: 4
                font.pixelSize: 14
                placeholderText: "Keywords, durch Komma getrennt"
                text: table.rowData(table.currentRow) ? table.rowData(table.currentRow).keywords : ""
                Component.onCompleted: { forceActiveFocus(); cursorPosition = text.length }
                onTextEdited: ke.update()
                Keys.onPressed: (event) => {
                    const hasList = ke.completions.length > 0
                    if (event.key === Qt.Key_Down && hasList) {
                        ke.highlighted = Math.min(ke.completions.length - 1, ke.highlighted + 1); event.accepted = true
                    } else if (event.key === Qt.Key_Up && hasList) {
                        ke.highlighted = Math.max(-1, ke.highlighted - 1); event.accepted = true
                    } else if (event.key === Qt.Key_Tab && hasList) {
                        ke.complete(ke.completions[Math.max(0, ke.highlighted)]); event.accepted = true
                    } else if ((event.key === Qt.Key_Return || event.key === Qt.Key_Enter) && hasList && ke.highlighted >= 0) {
                        ke.complete(ke.completions[ke.highlighted]); event.accepted = true
                    } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
                        table.commitKeywords(text, false); event.accepted = true
                    } else if (event.key === Qt.Key_Escape) {
                        if (hasList) { ke.completions = []; ke.highlighted = -1 } else table.endEdit()
                        event.accepted = true
                    } else if (event.key === Qt.Key_Tab || event.key === Qt.Key_Backtab) {
                        event.accepted = true
                    }
                }
                onActiveFocusChanged: if (!activeFocus && table.editing && !(keywordAsk && keywordAsk.visible)) Qt.callLater(() => { if (table.editing && !field.activeFocus && !(keywordAsk && keywordAsk.visible)) table.endEdit() })
            }
            Popup {
                id: pop
                y: ke.height
                width: Math.max(ke.width * 0.7, 220)
                padding: 4
                closePolicy: Popup.NoAutoClose
                visible: table.editing && ke.completions.length > 0
                background: Rectangle { color: sx.surface; border.color: sx.border; radius: 6 }
                contentItem: Column {
                    Repeater {
                        model: ke.completions
                        delegate: Rectangle {
                            required property string modelData
                            required property int index
                            width: pop.width - 8; height: 28; radius: 4
                            color: index === ke.highlighted ? sx.tint(sx.accent, 0.25) : "transparent"
                            Label { anchors.verticalCenter: parent.verticalCenter; x: 8; text: parent.modelData; color: sx.text }
                            TapHandler { onTapped: ke.complete(parent.modelData) }
                        }
                    }
                    Label { text: "Tab übernimmt den ersten · ↓↑ wählen"; color: sx.muted; font.pixelSize: 11; padding: 4 }
                }
            }
        }
    }
    property var keywordAsk: null

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        // header
        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 34
            color: sx.surface2
            visible: pageModel.count > 0
            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 17
                spacing: 10
                Label { text: "Nr."; Layout.preferredWidth: table.colNum - 12; color: sx.muted; font.pixelSize: 12; font.weight: Font.DemiBold }
                Label { text: "Vorschau"; Layout.preferredWidth: table.colThumb; color: sx.muted; font.pixelSize: 12; font.weight: Font.DemiBold }
                Label { text: "Datum"; Layout.preferredWidth: table.colDate; color: table.currentColumn === 1 ? sx.accent : sx.muted; font.pixelSize: 12; font.weight: Font.DemiBold }
                Label { text: "Keywords"; Layout.fillWidth: true; color: table.currentColumn === 2 ? sx.accent : sx.muted; font.pixelSize: 12; font.weight: Font.DemiBold }
            }
            Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: sx.border }
        }

        ListView {
            id: list
            // Mausrad: Qt scrollt pro Rastung nur wenige Pixel, bei 96 px hohen
            // Zeilen fühlt sich das zäh an. Eine Rastung springt hier um
            // wheelRows ganze Zeilen. Touchpads behalten das weiche Scrollen.
            readonly property int wheelRows: 3
            WheelHandler {
                target: null
                acceptedDevices: PointerDevice.Mouse
                acceptedModifiers: Qt.NoModifier
                onWheel: (event) => {
                    const notches = event.angleDelta.y / 120
                    if (notches === 0)
                        return
                    const maxY = list.originY + Math.max(0, list.contentHeight - list.height)
                    const y = list.contentY - notches * list.wheelRows * sx.rowHeight
                    list.cancelFlick()
                    list.contentY = Math.max(list.originY, Math.min(maxY, y))
                    event.accepted = true
                }
            }
            // Strg+Mausrad über der Liste zoomt die Vorschau (wie dort).
            WheelHandler {
                target: null
                acceptedModifiers: Qt.ControlModifier
                onWheel: (event) => {
                    if (event.angleDelta.y !== 0)
                        table.zoomRequested(event.angleDelta.y > 0 ? 1.15 : 1 / 1.15)
                    event.accepted = true
                }
            }

            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            model: pageModel
            visible: pageModel.count > 0
            boundsBehavior: Flickable.StopAtBounds
            cacheBuffer: 600
            keyNavigationEnabled: false
            activeFocusOnTab: false
            ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
            section.property: "stack"
            section.criteria: ViewSection.FullString
            section.delegate: Rectangle {
                id: sec
                required property string section
                readonly property int src: parseInt(section.split("|")[0])
                width: ListView.view.width
                height: 34
                color: sx.surface3
                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 12; anchors.rightMargin: 6
                    Label { text: "▤"; color: sx.muted }
                    Label {
                        Layout.fillWidth: true
                        text: sec.section.substring(sec.section.indexOf("|") + 1)
                        color: sec.section.indexOf("fehlt") >= 0 ? sx.error : sx.text
                        font.weight: Font.DemiBold
                        elide: Text.ElideRight
                    }
                    ToolButton {
                        text: "▲"; implicitWidth: 30; implicitHeight: 30; font.pixelSize: 11
                        enabled: sec.src > 0
                        ToolTip.visible: hovered; ToolTip.text: "Stapel nach oben (Strg+Alt+↑)"
                        onClicked: Backend.moveSource(sec.src, -1)
                    }
                    ToolButton {
                        text: "▼"; implicitWidth: 30; implicitHeight: 30; font.pixelSize: 11
                        ToolTip.visible: hovered; ToolTip.text: "Stapel nach unten (Strg+Alt+↓)"
                        onClicked: Backend.moveSource(sec.src, 1)
                    }
                }
            }
            delegate: PageRow {
                id: rowItem
                view: table
                isCurrent: index === table.currentRow
                isSelected: table.isSelected(index) && (table.anchorRow !== table.currentRow)
                currentColumn: table.currentColumn
                editing: table.editing && index === table.currentRow

                Loader {
                    active: rowItem.editing && table.currentColumn === 1
                    sourceComponent: table.dateEditor
                    x: 12 + table.colNum - 12 + 10 + table.colThumb + 10
                    width: table.colDate + 40
                    anchors.verticalCenter: parent.verticalCenter
                    height: 46
                    z: 5
                }
                Loader {
                    active: rowItem.editing && table.currentColumn === 2
                    sourceComponent: table.keywordEditor
                    x: 12 + table.colNum - 12 + 10 + table.colThumb + 10 + table.colDate + 10
                    width: parent.width - x - 10
                    anchors.verticalCenter: parent.verticalCenter
                    height: 46
                    z: 5
                }
            }
        }

        // empty state
        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true
            visible: pageModel.count === 0
            Column {
                anchors.centerIn: parent
                spacing: 14
                width: Math.min(parent.width - 40, 380)
                Image {
                    anchors.horizontalCenter: parent.horizontalCenter
                    source: "../assets/sortex.svg"
                    sourceSize.width: 96; sourceSize.height: 96
                    opacity: 0.9
                }
                Label {
                    width: parent.width
                    horizontalAlignment: Text.AlignHCenter
                    text: "Stapel-Scans laden"
                    font.pixelSize: 20; font.weight: Font.DemiBold
                    color: sx.text
                }
                Label {
                    width: parent.width
                    wrapMode: Text.WordWrap
                    horizontalAlignment: Text.AlignHCenter
                    color: sx.muted
                    text: "Alle PDF-Stapel eines Scan-Durchgangs auf einmal wählen oder hierher ziehen. Sortex behandelt sie als eine durchgehende Seitenfolge."
                }
                Button {
                    anchors.horizontalCenter: parent.horizontalCenter
                    text: "Stapel laden …  (Strg+O)"
                    highlighted: true
                    onClicked: table.requestLoad()
                }
            }
        }
    }

    // Strg+Mausrad über der Seitenliste: Vorschau zoomen
    signal zoomRequested(real factor)
}
