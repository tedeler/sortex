import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import de.sortex.app

// One row of the page view.
Item {
    id: root
    // set by the table
    property var view
    property bool isCurrent: false
    property bool isSelected: false
    property int currentColumn: 1
    property bool editing: false
    property bool shown: true             // false = hidden by the filter

    // model roles
    required property int index
    required property int row
    required property int num
    required property bool moved          // moved away from its place in the paper stack
    required property int srcPage
    required property string srcPath
    required property string category
    required property int rot
    required property int suggested
    required property bool blank
    required property string date
    required property string keywords
    required property string thumb
    required property int docNo
    required property bool complete

    readonly property bool isFirst: category === "first"
    readonly property bool incomplete: isFirst && !complete
    readonly property color catColor: sx.categoryColor(category)

    height: shown ? sx.rowHeight : 0
    visible: shown
    width: ListView.view ? ListView.view.width : 400

    Rectangle {
        anchors.fill: parent
        color: root.isSelected ? sx.tint(sx.accent, sx.dark ? 0.22 : 0.14) : sx.surface
    }
    Rectangle {
        anchors.fill: parent
        color: sx.rowTint(root.category)
    }
    // striped background: first page that is not fully defined yet
    Canvas {
        anchors.fill: parent
        visible: root.incomplete
        property color c1: sx.tint(sx.first, sx.dark ? 0.22 : 0.18)
        property color c2: sx.tint(sx.faint, sx.dark ? 0.20 : 0.16)
        onC1Changed: requestPaint()
        onWidthChanged: requestPaint()
        onPaint: {
            const ctx = getContext("2d")
            ctx.reset()
            const s = 14
            for (let x = -height; x < width + height; x += s * 2) {
                ctx.fillStyle = c1
                ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x + s, 0); ctx.lineTo(x + s - height, height); ctx.lineTo(x - height, height); ctx.closePath(); ctx.fill()
                ctx.fillStyle = c2
                ctx.beginPath(); ctx.moveTo(x + s, 0); ctx.lineTo(x + 2 * s, 0); ctx.lineTo(x + 2 * s - height, height); ctx.lineTo(x + s - height, height); ctx.closePath(); ctx.fill()
            }
        }
    }
    // category bar
    Rectangle {
        width: 5; height: parent.height
        color: root.category === "undefined" ? sx.border : root.catColor
    }
    Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: sx.border }
    // document boundary: thicker line above a first page
    Rectangle {
        visible: root.isFirst && root.index > 0
        anchors.top: parent.top; width: parent.width; height: 2
        color: sx.tint(sx.first, 0.7)
    }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 12
        anchors.rightMargin: 10
        spacing: 10

        // --- number + category pill
        ColumnLayout {
            Layout.preferredWidth: view.colNum - 12
            Layout.maximumWidth: view.colNum - 12
            spacing: 4
            // original number (position in the paper stack), also for moved pages
            RowLayout {
                spacing: 3
                Label {
                    text: root.num
                    font.pixelSize: 19
                    font.weight: Font.DemiBold
                    color: root.category === "delete" ? sx.faint : sx.text
                }
                Label {
                    visible: root.moved
                    text: "\u21C5"
                    font.pixelSize: 12
                    color: sx.tint(sx.accent, 0.8)
                    Layout.alignment: Qt.AlignVCenter
                }
            }
            Rectangle {
                radius: 9
                implicitHeight: 18
                implicitWidth: pill.implicitWidth + 14
                color: root.category === "undefined" ? sx.surface3 : root.catColor
                Label {
                    id: pill
                    anchors.centerIn: parent
                    font.pixelSize: 11
                    font.weight: Font.DemiBold
                    color: root.category === "undefined" ? sx.muted : (sx.dark ? "#10161c" : "white")
                    text: root.category === "first" ? "Dok " + root.docNo
                        : root.category === "follow" ? "Folge"
                        : root.category === "delete" ? "Löschen" : "Folge?"
                }
            }
            Label {
                text: root.moved ? "verschoben" : "S. " + root.srcPage
                font.pixelSize: 11
                font.italic: root.moved
                color: root.moved ? sx.tint(sx.accent, 0.8) : sx.faint
            }
        }

        // --- thumbnail
        Item {
            Layout.preferredWidth: view.colThumb
            Layout.fillHeight: true
            Rectangle {
                id: thumbFrame
                anchors.centerIn: parent
                readonly property bool turned: root.rot === 90 || root.rot === 270
                width: turned ? 80 : 58
                height: turned ? 58 : 80
                color: sx.surface2
                border.color: sx.border
                Image {
                    anchors.centerIn: parent
                    width: thumbFrame.turned ? parent.height : parent.width
                    height: thumbFrame.turned ? parent.width : parent.height
                    rotation: root.rot
                    source: root.thumb
                    asynchronous: true
                    cache: true
                    fillMode: Image.PreserveAspectFit
                    sourceSize.width: 120
                    opacity: root.category === "delete" ? 0.45 : 1
                }
                BusyIndicator {
                    anchors.centerIn: parent
                    running: root.thumb === ""
                    visible: running
                    width: 28; height: 28
                }
            }
            Rectangle {
                visible: root.suggested >= 0
                anchors.right: parent.right; anchors.top: parent.top; anchors.topMargin: 6
                width: 22; height: 22; radius: 11
                color: sx.warn
                Label { anchors.centerIn: parent; text: "↻"; color: "white"; font.pixelSize: 14; font.bold: true }
                ToolTip.visible: sugHover.hovered
                ToolTip.text: "Drehung um " + root.suggested + "° vorgeschlagen – D übernimmt sie"
                HoverHandler { id: sugHover }
            }
        }

        // --- date cell
        Item {
            id: dateCell
            Layout.preferredWidth: view.colDate
            Layout.fillHeight: true
            Rectangle {
                anchors.fill: parent; anchors.margins: 6
                radius: 6
                color: "transparent"
                border.width: root.isCurrent && root.currentColumn === 1 && !root.editing ? 2 : 0
                border.color: sx.accent
            }
            Label {
                anchors.verticalCenter: parent.verticalCenter
                x: 10; width: parent.width - 16
                elide: Text.ElideRight
                visible: !(root.editing && root.currentColumn === 1)
                text: root.isFirst ? (root.date !== "" ? root.date : "Datum fehlt")
                    : root.category === "delete" ? (root.blank ? "leer erkannt" : "")
                    : "↳ Dok " + root.docNo
                color: root.isFirst ? (root.date !== "" ? sx.text : sx.error) : sx.faint
                font.pixelSize: root.isFirst ? 14 : 12
                font.italic: !root.isFirst
                font.family: root.isFirst && root.date !== "" ? sx.mono : font.family
            }
        }

        // --- keyword cell
        Item {
            id: kwCell
            Layout.fillWidth: true
            Layout.fillHeight: true
            Rectangle {
                anchors.fill: parent; anchors.margins: 6
                radius: 6
                color: "transparent"
                border.width: root.isCurrent && root.currentColumn === 2 && !root.editing ? 2 : 0
                border.color: sx.accent
            }
            Flow {
                visible: !(root.editing && root.currentColumn === 2)
                anchors.verticalCenter: parent.verticalCenter
                x: 10; width: parent.width - 16
                spacing: 5
                clip: true
                height: Math.min(implicitHeight, parent.height - 12)
                Repeater {
                    model: root.isFirst && root.keywords !== "" ? root.keywords.split(", ") : []
                    delegate: Rectangle {
                        required property string modelData
                        radius: 11
                        height: 22
                        width: chip.implicitWidth + 16
                        color: sx.surface3
                        border.color: sx.border
                        Label { id: chip; anchors.centerIn: parent; text: parent.modelData; font.pixelSize: 12; color: sx.text }
                    }
                }
                Label {
                    visible: root.isFirst && root.keywords === ""
                    text: "Keywords fehlen"
                    color: sx.error
                    font.pixelSize: 13
                }
            }
            Label {
                visible: root.rot !== 0
                anchors.right: parent.right; anchors.bottom: parent.bottom; anchors.margins: 6
                text: "↻ " + root.rot + "°"
                font.pixelSize: 11
                color: sx.muted
            }
        }
    }

    // focus frame of the whole row
    Rectangle {
        anchors.fill: parent
        color: "transparent"
        border.width: root.isCurrent ? 2 : 0
        border.color: sx.tint(sx.accent, 0.55)
    }

    // rows being dragged fade out; the insert line shows where they land
    Rectangle {
        anchors.fill: parent
        visible: root.view && root.view.isDragged(root.index)
        color: sx.surface
        opacity: 0.6
    }

    TapHandler {
        acceptedButtons: Qt.RightButton
        onTapped: (eventPoint, button) => root.view.openContextMenu(root.index, root, eventPoint.position.x, eventPoint.position.y)
    }
    // drag handle: number column. Drag to move the page (or the selection).
    MouseArea {
        id: handle
        x: 0; y: 0; width: 12 + root.view.colNum; height: parent.height
        z: 10
        acceptedButtons: Qt.LeftButton
        preventStealing: true
        cursorShape: dragging ? Qt.ClosedHandCursor : Qt.OpenHandCursor
        property bool dragging: false
        property real pressY: 0
        onPressed: (mouse) => { pressY = mouse.y; dragging = false }
        onPositionChanged: (mouse) => {
            if (!dragging && Math.abs(mouse.y - pressY) > 8) { dragging = true; root.view.beginDrag(root.index) }
            if (dragging) {
                const p = mapToItem(root.ListView.view, mouse.x, mouse.y)
                root.view.dragMove(p.x, p.y)
            }
        }
        onReleased: (mouse) => {
            if (dragging) { dragging = false; root.view.endDrag() }
            else root.view.clickRow(root.index, root.view.currentColumn, mouse.modifiers)
        }
        onCanceled: { dragging = false; root.view.cancelDrag() }
        ToolTip.visible: containsMouse && !pressed
        ToolTip.delay: 900
        ToolTip.text: (root.moved
                ? "Verschoben. Originalposition: Seite " + root.num + " im Papierstapel (Stapelseite " + root.srcPage + "), jetzt an Position " + (root.index + 1) + ".\n"
                : "")
            + "Ziehen verschiebt die Seite (Alt+↑/↓)"
        hoverEnabled: true
    }
    TapHandler {
        acceptedButtons: Qt.LeftButton
        onTapped: (eventPoint, button) => {
            const x = eventPoint.position.x
            const col = x > kwCell.x ? 2 : (x > dateCell.x ? 1 : root.view.currentColumn)
            root.view.clickRow(root.index, col, eventPoint.modifiers)
        }
        onDoubleTapped: (eventPoint, button) => {
            const x = eventPoint.position.x
            const col = x > kwCell.x ? 2 : 1
            root.view.clickRow(root.index, col, 0)
            root.view.startEdit()
        }
    }
}
