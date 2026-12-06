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
    readonly property bool menuOpen: rowMenu.opened
    property string filter: "all"         // all, output, deleted, first
    property string pendingText: ""       // typed into a cell before the editor opened
    property int dragFrom: -1             // row where a drag started
    property int dropIndex: -1            // insert position while dragging
    property int dragCount: 0             // number of rows being dragged
    property real dragX: 0                // mouse position while dragging (list coordinates)
    property real dragY: 0
    property var collapsed: ({})          // stack path -> true when its pages are folded away
    property int stackDragFrom: -1        // source index of the stack being dragged
    property int stackDropTarget: -1      // new position of the dragged stack
    property var collapsedBeforeDrag: null
    property real stackDragY: 0
    property string stackDragName: ""
    readonly property int sectionHeight: 34
    readonly property int colNum: 84
    readonly property int colThumb: 84
    readonly property int colDate: 122

    signal requestLoad()
    signal toast(string kind, string text)
    signal askNewKeywords(var rows, string text, var words)
    signal copyText(string text)
    signal pasteRequested()

    ListModel { id: pageModel }
    // number of rows that pass the filter (updated on model changes)
    property int filterCount: 0
    function updateFilterCount() { filterCount = visibleCount() }
    onFilterChanged: updateFilterCount()
    Connections {
        target: pageModel
        function onCountChanged() { table.updateFilterCount() }
        function onDataChanged() { table.updateFilterCount() }
    }

    function rowData(i) { return i >= 0 && i < pageModel.count ? pageModel.get(i) : null }

    // --- filter
    readonly property var filterNames: ({ all: "Alle Seiten", output: "Nur Ausgabe", deleted: "Nur gelöschte", first: "Nur erste Seiten" })
    function categoryPasses(cat) {
        if (filter === "output") return cat !== "delete"
        if (filter === "deleted") return cat === "delete"
        if (filter === "first") return cat === "first"
        return true
    }
    function rowShown(cat, path) { return categoryPasses(cat) && !collapsed[path] }
    function passes(i) { const d = rowData(i); return d !== null && rowShown(d.category, d.srcPath) }
    // the current row is folded away inside a collapsed stack
    readonly property bool currentHidden: currentRow >= 0 && currentRow < pageModel.count && collapsed[pageModel.get(currentRow).srcPath] === true
    // nearest visible row from `row` in direction dir (0 = both)
    function nearestVisible(row, dir) {
        if (pageModel.count === 0) return -1
        row = Math.max(0, Math.min(pageModel.count - 1, row))
        if (passes(row)) return row
        for (let k = 1; k < pageModel.count; k++) {
            if (dir >= 0 && row + k < pageModel.count && passes(row + k)) return row + k
            if (dir <= 0 && row - k >= 0 && passes(row - k)) return row - k
        }
        return -1
    }
    function visibleCount() {
        let n = 0
        for (let i = 0; i < pageModel.count; i++) if (categoryPasses(pageModel.get(i).category)) n++
        return n
    }
    // the view as after program start (used when the project is closed)
    function resetView() {
        filter = "all"
        collapsed = ({})
        currentRow = -1; anchorRow = -1
    }
    function setFilter(f) {
        filter = f
        const r = nearestVisible(currentRow < 0 ? 0 : currentRow, 0)
        if (r >= 0) setCurrent(r, false)
        else { currentRow = -1; anchorRow = -1 }
        toast("info", "Filter: " + filterNames[f])
    }

    function reload() {
        // the delegates holding the mouse are destroyed: their release never comes
        cancelDrag()
        if (stackDragFrom >= 0) endStackDrag(false)
        const rows = JSON.parse(Backend.pagesJson())
        pageModel.clear()
        for (let i = 0; i < rows.length; i++)
            pageModel.append(rows[i])
        // forget folded stacks that are no longer loaded
        const keep = {}
        for (let i = 0; i < rows.length; i++) if (collapsed[rows[i].srcPath]) keep[rows[i].srcPath] = true
        collapsed = keep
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
        for (let i = lo; i <= hi; i++) if (passes(i)) out.push(i)
        return out
    }
    function selectedJson() { return JSON.stringify(selectedRows()) }
    // the whole selected range, including rows hidden by the filter (for moving)
    function rangeRows() {
        if (currentRow < 0) return []
        const a = anchorRow < 0 ? currentRow : anchorRow
        const out = []
        for (let i = Math.min(a, currentRow); i <= Math.max(a, currentRow); i++) out.push(i)
        return out
    }
    function isSelected(i) {
        if (currentRow < 0) return false
        const a = anchorRow < 0 ? currentRow : anchorRow
        return i >= Math.min(a, currentRow) && i <= Math.max(a, currentRow)
    }

    function setCurrent(row, extend) {
        if (pageModel.count === 0) return
        row = Math.max(0, Math.min(pageModel.count - 1, row))
        if (!passes(row)) { const v = nearestVisible(row, 0); if (v < 0) return; row = v }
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
        if (currentRow < 0) { setCurrent(nearestVisible(0, 1), false); return }
        // the "deleted" filter shows only deleted rows: never skip them there
        const skip = skipDeleted && filter !== "deleted"
        let r = currentRow
        for (;;) {
            const n = Backend.step(r, dir, skip)
            if (n === r) return
            r = n
            if (passes(r)) break
        }
        setCurrent(r, extend)
    }
    function jumpBy(n) {
        let r = currentRow, left = Math.abs(n)
        const dir = n > 0 ? 1 : -1
        while (left > 0) {
            const next = nearestVisible(r + dir, dir)
            if (next < 0 || (dir > 0 ? next <= r : next >= r)) break
            r = next; left--
        }
        setCurrent(r, false)
    }

    // --- moving pages
    function moveSelection(dir) {
        if (currentRow < 0 || currentHidden) return
        const rows = rangeRows()
        if (rows.length === 0) return
        const curIsLast = currentRow >= (anchorRow < 0 ? currentRow : anchorRow)
        const moved = JSON.parse(Backend.moveRows(JSON.stringify(rows), dir))
        if (moved.length === 0) return
        selectMoved(moved, curIsLast)
    }
    function selectMoved(moved, curIsLast) {
        anchorRow = curIsLast ? moved[0] : moved[moved.length - 1]
        currentRow = curIsLast ? moved[moved.length - 1] : moved[0]
        list.positionViewAtIndex(currentRow, ListView.Contain)
    }
    function beginDrag(row) {
        if (editing) commitOrCancel()
        if (!isSelected(row)) setCurrent(row, false)
        dragFrom = row
        dropIndex = -1
        dragCount = isSelected(row) ? rangeRows().length : 1
    }
    function dragMove(xInList, yInList) {
        if (dragFrom < 0) return
        dragX = xInList; dragY = yInList
        if (yInList < 40) list.contentY = Math.max(list.originY, list.contentY - 24)
        else if (yInList > list.height - 40) list.contentY = Math.min(Math.max(list.originY, list.originY + list.contentHeight - list.height), list.contentY + 24)
        const y = list.contentY + yInList
        const i = list.indexAt(10, y)
        if (i < 0) return
        const item = list.itemAtIndex(i)
        if (!item) return
        dropIndex = y > item.y + item.height / 2 ? i + 1 : i
    }
    function endDrag() {
        const from = dragFrom, to = dropIndex
        dragFrom = -1; dropIndex = -1
        if (from < 0 || to < 0) return
        const rows = isSelected(from) ? rangeRows() : [from]
        // target position counted after removing the moved rows
        let target = to
        for (let i = 0; i < rows.length; i++) if (rows[i] < to) target--
        const moved = JSON.parse(Backend.moveRowsTo(JSON.stringify(rows), Math.max(0, target)))
        if (moved.length > 0) selectMoved(moved, true)
    }
    function cancelDrag() { dragFrom = -1; dropIndex = -1 }
    // row i is part of the running page drag
    function isDragged(i) { return dragFrom >= 0 && (isSelected(dragFrom) ? isSelected(i) : i === dragFrom) }
    function dropIndicatorY() {
        if (dropIndex < 0) return NaN
        const below = dropIndex >= pageModel.count
        const item = list.itemAtIndex(below ? pageModel.count - 1 : dropIndex)
        if (!item) return NaN
        // the indicator lives in the list's content item: content coordinates
        return below ? item.y + item.height : item.y
    }

    // --- stacks: fold and reorder
    function sectionParts(section) {
        const p = section.split("\u001f")
        return { src: parseInt(p[0]), path: p[1], pages: parseInt(p[2]), label: p.slice(3).join("\u001f") }
    }
    function setCollapsed(path, on) {
        const c = Object.assign({}, collapsed)
        if (on) c[path] = true; else delete c[path]
        collapsed = c
        afterCollapse(path, on)
    }
    // a folded current row stays current: its stack header shows the focus,
    // ↑/↓ continue with the next visible row, Strg+Alt+→ unfolds it again
    function afterCollapse(path, on) {
        if (currentRow >= 0 && rowData(currentRow).srcPath === path)
            list.positionViewAtIndex(currentRow, ListView.Contain)
    }
    // run a stack move and keep the cursor on the same pages
    function keepCurrent(action) {
        const key = (r) => { const d = rowData(r); return d ? d.srcPath + "\u001f" + d.srcPage : "" }
        const cur = key(currentRow), anc = key(anchorRow)
        action()
        for (let i = 0; i < pageModel.count; i++) {
            const k = key(i)
            if (k === cur) currentRow = i
            if (k === anc) anchorRow = i
        }
        if (currentRow >= 0) list.positionViewAtIndex(currentRow, ListView.Contain)
    }
    function moveStack(src, dir) { keepCurrent(() => Backend.moveSource(src, dir)) }
    function moveStackTo(src, target) { keepCurrent(() => Backend.moveSourceTo(src, target)) }
    function toggleCollapsed(path) { setCollapsed(path, !collapsed[path]) }
    // fold or unfold the stack of the current row
    function collapseCurrent(on) {
        if (currentRow < 0) return
        setCollapsed(rowData(currentRow).srcPath, on)
    }
    function collapseAll(on) {
        const c = {}
        if (on) for (let i = 0; i < pageModel.count; i++) c[pageModel.get(i).srcPath] = true
        collapsed = c
        if (on) return
        if (currentRow >= 0) list.positionViewAtIndex(currentRow, ListView.Contain)
    }
    function allCollapsed() {
        for (let i = 0; i < pageModel.count; i++) if (!collapsed[pageModel.get(i).srcPath]) return false
        return pageModel.count > 0
    }
    function sourceCount() {
        let n = 0
        for (let i = 0; i < pageModel.count; i++) n = Math.max(n, pageModel.get(i).source + 1)
        return n
    }
    // dragging a stack header: all stacks fold while dragging, so every
    // header is in view; the previous folding comes back after the drop
    function beginStackDrag(src, name, yInList) {
        if (editing) commitOrCancel()
        collapsedBeforeDrag = collapsed
        stackDragFrom = src
        stackDragName = name
        stackDropTarget = -1
        collapseAll(true)
        stackDragMove(yInList)
    }
    function stackDragMove(yInList) {
        if (stackDragFrom < 0) return
        stackDragY = yInList
        if (yInList < 40) list.contentY = Math.max(list.originY, list.contentY - 24)
        else if (yInList > list.height - 40) list.contentY = Math.min(Math.max(list.originY, list.originY + list.contentHeight - list.height), list.contentY + 24)
        const y = list.contentY + yInList
        let i = list.indexAt(10, y)
        if (i < 0) i = rowAtHeader(y)
        if (i < 0) i = y < list.originY + sectionHeight ? 0 : pageModel.count - 1
        if (i < 0) return
        stackDropTarget = rowData(i).source
    }
    function endStackDrag(drop) {
        const from = stackDragFrom, to = stackDropTarget
        stackDragFrom = -1; stackDropTarget = -1
        if (collapsedBeforeDrag !== null) { collapsed = collapsedBeforeDrag; collapsedBeforeDrag = null }
        if (drop && from >= 0 && to >= 0 && to !== from) moveStackTo(from, to)
        else if (currentRow >= 0) list.positionViewAtIndex(currentRow, ListView.Contain)
        table.forceActiveFocus()
    }
    // indexAt() ignores section headers and folded (zero height) rows:
    // find the row whose stack header lies at y (content coordinates)
    function rowAtHeader(y) {
        for (let i = 0; i < pageModel.count; i++) {
            if (i > 0 && pageModel.get(i - 1).stack === pageModel.get(i).stack) continue
            const item = list.itemAtIndex(i)
            if (item && y >= item.y - sectionHeight && y < item.y) return i
        }
        return -1
    }
    // y of the insert line for the dragged stack (content coordinates,
    // may be negative: NaN means no line)
    function stackIndicatorY() {
        if (stackDragFrom < 0 || stackDropTarget < 0 || stackDropTarget === stackDragFrom) return NaN
        const down = stackDropTarget > stackDragFrom
        // first (moving up) or last (moving down) row of the target stack
        let r = -1
        for (let i = 0; i < pageModel.count; i++) {
            if (pageModel.get(i).source !== stackDropTarget) continue
            if (!down) { r = i; break }
            r = i
        }
        if (r < 0) return NaN
        const item = list.itemAtIndex(r)
        if (!item) return NaN
        if (down) return item.y + item.height
        // the header sits above the first row of its stack
        return item.y - sectionHeight
    }

    // --- context menu (right click on a row)
    function openContextMenu(row, item, x, y) {
        if (editing) commitOrCancel()
        if (!isSelected(row)) setCurrent(row, false)
        table.forceActiveFocus()
        rowMenu.popup(item, x, y)
    }
    Menu {
        id: rowMenu
        width: 360
        // the shortcuts only show here (right-aligned) and act while this menu is open;
        // otherwise the main window's actions handle the same keys
        MenuItem { action: Action { text: "Erste Seite"; shortcut: "F"; enabled: rowMenu.opened; onTriggered: table.setCategory("first") } }
        MenuItem { action: Action { text: "Folgeseite"; shortcut: "S"; enabled: rowMenu.opened; onTriggered: table.setCategory("follow") } }
        MenuItem { action: Action { text: "Löschen"; shortcut: "X"; enabled: rowMenu.opened; onTriggered: table.setCategory("delete") } }
        MenuSeparator {}
        MenuItem { action: Action { text: "Rechts drehen"; shortcut: "R"; enabled: rowMenu.opened; onTriggered: table.rotate(90) } }
        MenuItem { action: Action { text: "Links drehen"; shortcut: "Shift+R"; enabled: rowMenu.opened; onTriggered: table.rotate(-90) } }
        MenuItem { action: Action { text: "Vorgeschlagene Drehung übernehmen"; shortcut: "D"
                                    enabled: rowMenu.opened && table.currentRow >= 0 && table.rowData(table.currentRow) !== null && table.rowData(table.currentRow).suggested >= 0
                                    onTriggered: table.acceptRotation() } }
        MenuSeparator {}
        MenuItem { action: Action { text: "Nach oben verschieben"; shortcut: "Alt+Up"; enabled: rowMenu.opened; onTriggered: table.moveSelection(-1) } }
        MenuItem { action: Action { text: "Nach unten verschieben"; shortcut: "Alt+Down"; enabled: rowMenu.opened; onTriggered: table.moveSelection(1) } }
        MenuSeparator {}
        MenuItem { action: Action { text: "Datum und Keywords kopieren"; shortcut: "Ctrl+C"
                                    enabled: rowMenu.opened && table.currentRow >= 0 && table.rowData(table.currentRow) !== null && table.rowData(table.currentRow).category === "first"
                                    onTriggered: table.copyText(Backend.cellText(table.currentRow, 0)) } }
        onClosed: table.forceActiveFocus()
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
        if (currentRow < 0 || editing || currentHidden) return
        const d = rowData(currentRow)
        if (d.category !== "first") {
            pendingText = ""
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
        if (alt && !ctrl && !shift && (event.key === Qt.Key_Up || event.key === Qt.Key_Down)) {
            moveSelection(event.key === Qt.Key_Up ? -1 : 1)
            event.accepted = true
            return
        }
        if (alt) return
        // typing a digit in the date column starts the date input with it
        if (!ctrl && currentColumn === 1 && event.text.length === 1 && event.text >= "0" && event.text <= "9") {
            pendingText = event.text
            startEdit()
            event.accepted = true
            return
        }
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
            // in the page column Entf marks the page as deleted (like X)
            if (currentColumn === 0) setCategory("delete"); else clearCells()
            break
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
                Component.onCompleted: {
                    forceActiveFocus()
                    if (table.pendingText !== "") { text = table.pendingText; cursorPosition = text.length; table.pendingText = "" }
                    else selectAll()
                    if (de.suggestions.length > 0) pop.open()
                }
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
                onActiveFocusChanged: if (!activeFocus && table.editing && !NativeDialogs.active) Qt.callLater(() => { if (table.editing && !field.activeFocus && !NativeDialogs.active) table.endEdit() })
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

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        // filter bar
        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 40
            color: sx.surface
            visible: pageModel.count > 0
            RowLayout {
                anchors.fill: parent
                anchors.leftMargin: 10; anchors.rightMargin: 10
                spacing: 4
                Label { text: "Zeigen:"; color: sx.muted; font.pixelSize: 12; rightPadding: 4 }
                Repeater {
                    model: [["all", "Alle", "Strg+Alt+1"], ["output", "Ausgabe", "Strg+Alt+2"], ["deleted", "Gelöscht", "Strg+Alt+3"], ["first", "Erste Seiten", "Strg+Alt+4"]]
                    delegate: Rectangle {
                        required property var modelData
                        readonly property bool active: table.filter === modelData[0]
                        radius: 14; height: 28
                        width: flbl.implicitWidth + 24
                        color: active ? sx.tint(sx.accent, 0.18) : "transparent"
                        border.color: active ? sx.accent : sx.border
                        Label { id: flbl; anchors.centerIn: parent; text: parent.modelData[1]; font.pixelSize: 12
                                color: parent.active ? sx.accent : sx.text; font.weight: parent.active ? Font.DemiBold : Font.Normal }
                        TapHandler { onTapped: { table.setFilter(parent.modelData[0]); table.forceActiveFocus() } }
                        ToolTip.visible: fhov.hovered; ToolTip.text: modelData[2]
                        HoverHandler { id: fhov }
                    }
                }
                Item { Layout.fillWidth: true }
                ToolButton {
                    readonly property bool allFolded: table.allCollapsed()
                    text: allFolded ? "▾ Alle ausklappen" : "▸ Alle einklappen"
                    font.pixelSize: 12
                    implicitHeight: 32
                    focusPolicy: Qt.NoFocus
                    onClicked: { table.collapseAll(!allFolded); table.forceActiveFocus() }
                }
                Label {
                    visible: table.filter !== "all"
                    text: table.filterCount + " von " + pageModel.count + " Seiten"
                    color: sx.muted; font.pixelSize: 12
                }
            }
            Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: sx.border }
        }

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
            // Unter Wayland meldet Qt auch das Mausrad als Touchpad-Gerät;
            // dort unterscheidet die Scroll-Phase: ein echtes Touchpad sendet
            // ScrollBegin/ScrollUpdate, ein Mausrad NoScrollPhase.
            readonly property int wheelRows: 3
            readonly property bool wayland: Qt.platform.pluginName.startsWith("wayland")
            WheelHandler {
                target: null
                acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
                acceptedModifiers: Qt.NoModifier
                onWheel: (event) => {
                    const mouseWheel = event.device.type === PointerDevice.Mouse
                        || (list.wayland && event.phase === Qt.NoScrollPhase)
                    if (!mouseWheel) {
                        event.accepted = false
                        return
                    }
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
            // Touchpad: unter Wayland kommt auch das Mausrad als Touchpad an.
            WheelHandler {
                target: null
                acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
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
            // insert position while dragging pages. The line lives in the
            // content item (not the list itself), so it scrolls with the rows;
            // contentHeight/originY make the binding follow every relayout.
            Rectangle {
                parent: list.contentItem
                z: 20
                readonly property real lineY: { list.contentHeight; list.originY; return table.dropIndicatorY() }
                visible: table.dragFrom >= 0 && table.dropIndex >= 0 && !isNaN(lineY)
                y: lineY - 2
                width: list.width; height: 4; radius: 2
                color: sx.accent
            }
            // insert position while dragging a stack
            Rectangle {
                parent: list.contentItem
                z: 20
                readonly property real lineY: { list.contentHeight; list.originY; return table.stackIndicatorY() }
                visible: table.stackDragFrom >= 0 && !isNaN(lineY)
                y: lineY - 2
                width: list.width; height: 4; radius: 2
                color: sx.accent
            }
            section.property: "stack"
            section.criteria: ViewSection.FullString
            section.delegate: Rectangle {
                id: sec
                required property string section
                readonly property var info: table.sectionParts(section)
                readonly property bool folded: table.collapsed[info.path] === true
                readonly property bool dragged: table.stackDragFrom === info.src
                readonly property bool focused: table.currentHidden && table.rowData(table.currentRow) !== null
                                                && table.rowData(table.currentRow).srcPath === info.path
                width: ListView.view.width
                height: table.sectionHeight
                color: dragged ? sx.tint(sx.accent, 0.18) : sx.surface3
                opacity: dragged ? 0.7 : 1
                Rectangle {
                    anchors.fill: parent
                    color: "transparent"
                    border.width: sec.focused ? 2 : 0
                    border.color: sx.tint(sx.accent, 0.55)
                }
                // click folds/unfolds, dragging moves the whole stack
                MouseArea {
                    id: secDrag
                    anchors.fill: parent
                    acceptedButtons: Qt.LeftButton
                    preventStealing: true
                    hoverEnabled: true
                    cursorShape: dragging ? Qt.ClosedHandCursor : Qt.PointingHandCursor
                    property bool dragging: false
                    property real pressY: 0
                    onPressed: (mouse) => { pressY = mouse.y; dragging = false }
                    onPositionChanged: (mouse) => {
                        if (!pressed) return
                        const p = mapToItem(list, mouse.x, mouse.y)
                        if (!dragging && Math.abs(mouse.y - pressY) > 8) {
                            dragging = true
                            table.beginStackDrag(sec.info.src, sec.info.label, p.y)
                        } else if (dragging) table.stackDragMove(p.y)
                    }
                    onReleased: {
                        if (dragging) { dragging = false; table.endStackDrag(true) }
                        else { table.toggleCollapsed(sec.info.path); table.forceActiveFocus() }
                    }
                    onCanceled: { if (dragging) { dragging = false; table.endStackDrag(false) } }
                    ToolTip.visible: containsMouse && !pressed
                    ToolTip.delay: 900
                    ToolTip.text: "Klicken klappt den Stapel ein oder aus (Strg+Alt+←/→), Ziehen verschiebt ihn"
                }
                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 8; anchors.rightMargin: 6
                    spacing: 6
                    Label { text: sec.folded ? "▸" : "▾"; color: sx.muted; font.pixelSize: 15; Layout.preferredWidth: 14 }
                    Label { text: "⠿"; color: sx.faint; font.pixelSize: 14 }
                    Label {
                        Layout.fillWidth: true
                        text: sec.info.label
                        color: sec.info.label.indexOf("fehlt") >= 0 ? sx.error : sx.text
                        font.weight: Font.DemiBold
                        elide: Text.ElideRight
                    }
                    Label { text: sec.info.pages + (sec.info.pages === 1 ? " Seite" : " Seiten"); color: sx.muted; font.pixelSize: 12 }
                    ToolButton {
                        text: "▲"; implicitWidth: 30; implicitHeight: 30; font.pixelSize: 11
                        enabled: sec.info.src > 0
                        ToolTip.visible: hovered; ToolTip.text: "Stapel nach oben (Strg+Alt+↑)"
                        onClicked: table.moveStack(sec.info.src, -1)
                    }
                    ToolButton {
                        text: "▼"; implicitWidth: 30; implicitHeight: 30; font.pixelSize: 11
                        enabled: sec.info.src < table.sourceCount() - 1
                        ToolTip.visible: hovered; ToolTip.text: "Stapel nach unten (Strg+Alt+↓)"
                        onClicked: table.moveStack(sec.info.src, 1)
                    }
                }
            }
            delegate: PageRow {
                id: rowItem
                view: table
                shown: table.rowShown(category, srcPath)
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

        Label {
            Layout.fillWidth: true
            visible: pageModel.count > 0 && table.filterCount === 0
            horizontalAlignment: Text.AlignHCenter
            topPadding: 30; bottomPadding: 30
            text: "Keine Seiten für den Filter „" + table.filterNames[table.filter] + "“"
            color: sx.muted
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

    // the stack being dragged follows the mouse
    Rectangle {
        z: 30
        visible: table.stackDragFrom >= 0
        x: 40
        y: list.mapToItem(table, 0, table.stackDragY).y + 14
        width: Math.min(ghostLbl.implicitWidth + 28, list.width - 48)
        height: 30; radius: 6
        color: sx.surface
        border.color: sx.accent; border.width: 2
        Label { id: ghostLbl; anchors.centerIn: parent; width: parent.width - 20; elide: Text.ElideRight
                text: "⠿  " + table.stackDragName; color: sx.text; font.weight: Font.DemiBold }
    }
    // the dragged page follows the mouse as a see-through thumbnail
    Item {
        id: pageGhost
        z: 30
        visible: table.dragFrom >= 0
        readonly property var page: table.rowData(table.dragFrom)
        readonly property bool turned: page !== null && (page.rot === 90 || page.rot === 270)
        x: list.mapToItem(table, table.dragX, 0).x + 14
        y: list.mapToItem(table, 0, table.dragY).y - height / 2
        width: turned ? 96 : 70
        height: turned ? 70 : 96
        opacity: 0.6
        Rectangle {
            anchors.fill: parent
            color: sx.surface2
            border.color: sx.accent; border.width: 2
            Image {
                anchors.centerIn: parent
                width: pageGhost.turned ? parent.height - 4 : parent.width - 4
                height: pageGhost.turned ? parent.width - 4 : parent.height - 4
                rotation: pageGhost.page ? pageGhost.page.rot : 0
                source: pageGhost.page ? pageGhost.page.thumb : ""
                asynchronous: true
                cache: true
                fillMode: Image.PreserveAspectFit
                sourceSize.width: 120
            }
        }
    }
    // number of dragged pages (opaque, so it stays readable)
    Rectangle {
        z: 31
        visible: table.dragFrom >= 0 && table.dragCount > 1
        x: pageGhost.x + pageGhost.width - width / 2
        y: pageGhost.y - height / 2
        width: Math.max(height, countLbl.implicitWidth + 12); height: 22; radius: 11
        color: sx.accent
        Label { id: countLbl; anchors.centerIn: parent; text: table.dragCount; color: sx.accentText; font.pixelSize: 12; font.weight: Font.DemiBold }
    }
    // Strg+Mausrad über der Seitenliste: Vorschau zoomen
    signal zoomRequested(real factor)
}
