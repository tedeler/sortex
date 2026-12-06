import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import de.sortex.app

// Large view of the current page: Ctrl+wheel zooms around the mouse, left mouse
// button pans, every new page starts as "whole page".
//
// Page switches must feel instant (≤ 100 ms): the thumbnail is shown at once
// and replaced by the sharp image as soon as it is decoded. The large images
// of the neighbouring pages are rendered ahead by the backend and decoded
// ahead in a small pool of Image items, so ↓/↑ swaps to an image that is
// already in memory.
Rectangle {
    id: viewer
    color: sx.viewerBg

    property var page: null           // row object of the current page
    property string largeUrl: ""
    property real zoom: 1.0            // 1.0 = whole page
    readonly property int rot: page ? page.rot : 0
    readonly property bool turned: rot === 90 || rot === 270
    // page proportions: from the thumbnail (loaded synchronously), else the large image
    readonly property Item sizeRef: thumbImg.implicitWidth > 0 ? thumbImg : shownLarge
    readonly property real srcW: sizeRef && sizeRef.implicitWidth > 0 ? sizeRef.implicitWidth : 595
    readonly property real srcH: sizeRef && sizeRef.implicitHeight > 0 ? sizeRef.implicitHeight : 842

    // decoded large images: slot i shows slotUrls[i]; slotUse for LRU
    readonly property int poolSize: 7
    property var slotUrls: ["", "", "", "", "", "", ""]
    property var slotUse: [0, 0, 0, 0, 0, 0, 0]
    property int useClock: 0
    property Item shownLarge: null     // pool item showing largeUrl, once decoded

    function hold(url) {
        if (url === "") return
        let i = slotUrls.indexOf(url)
        if (i < 0) {
            // reuse the least recently used slot, never the one of the current page.
            // Before the first large image is known largeUrl is "", which must not
            // protect the empty slots: otherwise no slot is free and the first page
            // stays on its blurry thumbnail.
            i = -1
            for (let k = 0; k < poolSize; k++) {
                if (largeUrl !== "" && slotUrls[k] === largeUrl && largeUrl !== url) continue
                if (i < 0 || slotUse[k] < slotUse[i]) i = k
            }
            const u = slotUrls.slice(); u[i] = url; slotUrls = u
        }
        const use = slotUse.slice(); use[i] = ++useClock; slotUse = use
    }
    function updateShown() {
        for (let k = 0; k < pool.count; k++) {
            const it = pool.itemAt(k)
            if (it && it.url !== "" && it.url === largeUrl && it.status === Image.Ready) { shownLarge = it; return }
        }
        shownLarge = null
    }
    onLargeUrlChanged: updateShown()
    readonly property real boxW: turned ? srcH : srcW
    readonly property real boxH: turned ? srcW : srcH
    readonly property real fitScale: Math.min((flick.width - 32) / boxW, (flick.height - 32) / boxH)
    readonly property real viewScale: fitScale * zoom

    function fit() { zoom = 1.0; flick.contentX = 0; flick.contentY = 0 }
    // Zoom by factor f and keep the page point under (cx, cy) (Flickable
    // viewport coordinates) where it is; without a point the view centre.
    // The page is centred in the content, which is never smaller than the
    // viewport, so the point is tracked in page coordinates instead of
    // scaling contentX/Y.
    function zoomBy(f, cx, cy) {
        if (cx === undefined) { cx = flick.width / 2; cy = flick.height / 2 }
        const oldScale = viewScale
        const nz = Math.max(0.5, Math.min(12, zoom * f))
        if (nz === zoom) return
        const u = (flick.contentX + cx - (flick.contentWidth - boxW * oldScale) / 2) / oldScale
        const v = (flick.contentY + cy - (flick.contentHeight - boxH * oldScale) / 2) / oldScale
        zoom = nz
        const s = viewScale
        const x = (flick.contentWidth - boxW * s) / 2 + u * s - cx
        const y = (flick.contentHeight - boxH * s) / 2 + v * s - cy
        flick.cancelFlick()
        flick.contentX = Math.max(0, Math.min(flick.contentWidth - flick.width, x))
        flick.contentY = Math.max(0, Math.min(flick.contentHeight - flick.height, y))
    }
    function pan(dx, dy) {
        flick.contentX = Math.max(0, Math.min(flick.contentWidth - flick.width, flick.contentX + dx))
        flick.contentY = Math.max(0, Math.min(flick.contentHeight - flick.height, flick.contentY + dy))
    }

    onPageChanged: {
        if (!page) { largeUrl = ""; return }
        fit()
        const url = Backend.requestLarge(page.row)
        const near = JSON.parse(Backend.largeNeighbors(page.row))
        for (let i = near.length - 1; i >= 0; i--) hold(near[i])
        hold(url)
        largeUrl = url
    }
    Connections {
        target: Backend
        function onLargeImageReady(row, url) {
            if (!viewer.page) return
            if (viewer.page.row === row) { viewer.hold(url); viewer.largeUrl = url }
            else if (Math.abs(viewer.page.row - row) <= 4) viewer.hold(url)
        }
    }

    Flickable {
        id: flick
        anchors.fill: parent
        clip: true
        contentWidth: Math.max(width, viewer.boxW * viewer.viewScale + 32)
        contentHeight: Math.max(height, viewer.boxH * viewer.viewScale + 32)
        boundsBehavior: Flickable.StopAtBounds
        // Immer interaktiv, auch wenn die ganze Seite hineinpasst: sonst nimmt
        // niemand den Linksklick an, und Breeze (KDE) verschiebt bei
        // Klick+Ziehen auf "leere" Fensterflächen das ganze Fenster.
        interactive: true
        ScrollBar.vertical: ScrollBar { policy: viewer.zoom > 1.0 ? ScrollBar.AsNeeded : ScrollBar.AlwaysOff }
        ScrollBar.horizontal: ScrollBar { policy: viewer.zoom > 1.0 ? ScrollBar.AsNeeded : ScrollBar.AlwaysOff }

        // Strg+Mausrad zoomt zum Mauszeiger hin. Der Handler sitzt im
        // Flickable, damit er das Rad vor dem Flickable bekommt, das Strg+Rad
        // sonst selbst zum Scrollen verbrauchen würde.
        // acceptedDevices: Unter Wayland meldet Qt auch das Mausrad als
        // Touchpad-Gerät, sobald der Compositor Touchpad-Gesten kann (KWin).
        // Mit dem Standardwert (nur Maus) käme dort kein Rad-Ereignis an.
        WheelHandler {
            id: zoomWheel
            target: null
            acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad
            acceptedModifiers: Qt.ControlModifier
            onWheel: (event) => {
                const d = event.angleDelta.y !== 0 ? event.angleDelta.y : event.angleDelta.x
                if (d !== 0) {
                    const p = zoomWheel.parent.mapToItem(flick, event.x, event.y)
                    viewer.zoomBy(Math.pow(1.15, d / 120), p.x, p.y)
                }
                event.accepted = true
            }
        }

        Item {
            width: flick.contentWidth
            height: flick.contentHeight
            Rectangle {
                id: paper
                anchors.centerIn: parent
                width: viewer.boxW * viewer.viewScale
                height: viewer.boxH * viewer.viewScale
                color: "white"
                visible: viewer.page !== null
                layer.enabled: false
                // thumbnail: tiny, decoded synchronously, visible until the sharp image is ready
                Image {
                    id: thumbImg
                    anchors.centerIn: parent
                    width: viewer.srcW * viewer.viewScale
                    height: viewer.srcH * viewer.viewScale
                    rotation: viewer.rot
                    source: viewer.page ? viewer.page.thumb : ""
                    visible: viewer.shownLarge === null
                    fillMode: Image.Stretch
                    smooth: true
                    asynchronous: false
                }
                Repeater {
                    id: pool
                    model: viewer.poolSize
                    Image {
                        id: poolImg
                        required property int index
                        readonly property string url: viewer.slotUrls[index]
                        anchors.centerIn: parent
                        width: viewer.srcW * viewer.viewScale
                        height: viewer.srcH * viewer.viewScale
                        rotation: viewer.rot
                        source: url
                        visible: viewer.shownLarge === poolImg
                        fillMode: Image.Stretch
                        smooth: true
                        mipmap: true
                        asynchronous: true
                        cache: false
                        onStatusChanged: viewer.updateShown()
                        onUrlChanged: viewer.updateShown()
                    }
                }
            }
            // frame in the colour of the page category (as in the table)
            Rectangle {
                anchors.fill: paper
                anchors.margins: -5
                color: "transparent"
                radius: 3
                border.width: 5
                border.color: viewer.page ? (viewer.page.category === "undefined" ? sx.tint(sx.text, 0.25) : sx.categoryColor(viewer.page.category)) : "transparent"
                visible: paper.visible
            }
        }
    }
    // hint and loading
    BusyIndicator {
        anchors.centerIn: parent
        running: viewer.page !== null && viewer.shownLarge === null && thumbImg.status !== Image.Ready
        visible: running
    }
    Label {
        anchors.centerIn: parent
        visible: viewer.page === null
        text: "Keine Seite ausgewählt"
        color: sx.muted
    }

    // legend of the category colours
    Rectangle {
        anchors.top: parent.top; anchors.left: parent.left; anchors.margins: 12
        radius: 8
        color: sx.tint(sx.surface, 0.92)
        border.color: sx.border
        width: legend.implicitWidth + 20; height: legend.implicitHeight + 12
        visible: viewer.page !== null
        Row {
            id: legend
            anchors.centerIn: parent
            spacing: 12
            Repeater {
                model: [["first", "Erste Seite"], ["follow", "Folgeseite"], ["undefined", "Folge?"], ["delete", "Löschen"]]
                delegate: Row {
                    required property var modelData
                    spacing: 5
                    readonly property bool current: viewer.page !== null && viewer.page.category === modelData[0]
                    Rectangle {
                        anchors.verticalCenter: parent.verticalCenter
                        width: 12; height: 12; radius: 3
                        color: parent.modelData[0] === "undefined" ? sx.tint(sx.text, 0.25) : sx.categoryColor(parent.modelData[0])
                    }
                    Label {
                        text: parent.modelData[1]
                        font.pixelSize: 12
                        font.weight: parent.current ? Font.DemiBold : Font.Normal
                        color: parent.current ? sx.text : sx.muted
                    }
                }
            }
        }
    }

    // suggestion banner
    Rectangle {
        visible: viewer.page !== null && viewer.page.suggested >= 0
        anchors.top: parent.top; anchors.horizontalCenter: parent.horizontalCenter; anchors.topMargin: 52
        radius: 8
        color: sx.warn
        width: sugRow.implicitWidth + 24; height: 38
        RowLayout {
            id: sugRow
            anchors.centerIn: parent
            spacing: 12
            Label { text: "Diese Seite steht vermutlich verdreht – Drehung um " + (viewer.page ? viewer.page.suggested : 0) + "°?"; color: "white"; font.weight: Font.DemiBold }
            Button {
                text: "Übernehmen (D)"
                flat: true
                implicitHeight: 30
                onClicked: Backend.acceptRotation(JSON.stringify([viewer.page.row]))
            }
        }
    }

    // toolbar
    Rectangle {
        anchors.bottom: parent.bottom; anchors.horizontalCenter: parent.horizontalCenter; anchors.bottomMargin: 14
        radius: 10
        color: sx.tint(sx.surface, 0.94)
        border.color: sx.border
        width: tools.implicitWidth + 16; height: 44
        visible: viewer.page !== null
        RowLayout {
            id: tools
            anchors.centerIn: parent
            spacing: 2
            ToolButton { text: "⟲"; font.pixelSize: 17; onClicked: Backend.rotate(JSON.stringify([viewer.page.row]), -90); ToolTip.visible: hovered; ToolTip.text: "Links drehen (Umschalt+R)" }
            ToolButton { text: "⟳"; font.pixelSize: 17; onClicked: Backend.rotate(JSON.stringify([viewer.page.row]), 90); ToolTip.visible: hovered; ToolTip.text: "Rechts drehen (R)" }
            Rectangle { width: 1; height: 24; color: sx.border }
            ToolButton { text: "−"; font.pixelSize: 18; onClicked: viewer.zoomBy(1 / 1.25); ToolTip.visible: hovered; ToolTip.text: "Verkleinern (Strg+−)" }
            Label { text: Math.round(viewer.zoom * 100) + " %"; color: sx.muted; Layout.preferredWidth: 54; horizontalAlignment: Text.AlignHCenter }
            ToolButton { text: "+"; font.pixelSize: 18; onClicked: viewer.zoomBy(1.25); ToolTip.visible: hovered; ToolTip.text: "Vergrößern (Strg++)" }
            ToolButton { text: "Ganze Seite"; onClicked: viewer.fit(); ToolTip.visible: hovered; ToolTip.text: "Ganze Seite (Strg+0)" }
            Rectangle { width: 1; height: 24; color: sx.border }
            Label {
                text: viewer.page ? "Seite " + viewer.page.num + "  ·  Stapelseite " + viewer.page.srcPage
                    + (viewer.page.moved ? "  ·  verschoben, jetzt Position " + (viewer.page.row + 1) : "") : ""
                color: sx.muted
                rightPadding: 8; leftPadding: 6
            }
        }
    }
}
