import QtQuick
import QtQuick.Controls as Controls
import Quickshell
import Quickshell.Io
import qs.Commons
import qs.Ui

Panel {
  id: root
  moduleName: "youtube-captions"
  ipcTarget: ""
  manageIpc: false

  property Item anchorItem: null
  property var hostWidget: null
  property int stageRank: 0
  property string stageLabel: ""
  property string videoUrl: ""
  property bool running: false
  property string queueSuffix: ""
  readonly property color foreground: bar ? bar.foreground : Color.foreground
  readonly property string fontFamily: bar ? bar.fontFamily : Style.font.family
  readonly property var steps: [
    { rank: 1, icon: "🔗", label: "Found video" },
    { rank: 2, icon: "⬇️", label: "Fetching captions" },
    { rank: 3, icon: "✅", label: "Captions ready" },
    { rank: 4, icon: "🤖", label: "Starting Claude" },
    { rank: 5, icon: "📖", label: "Reading transcript" },
    { rank: 6, icon: "🧠", label: "Summarising" },
    { rank: 7, icon: "✍️", label: "Writing note" }
  ]

  property string lastTitle: ""
  property string lastUri: ""

  function openFromHotkey() { root.controller.show() }
  function reloadLastSummary() { lastFile.reload() }
  onOpenedChanged: if (opened) reloadLastSummary()

  FileView {
    id: lastFile
    path: Quickshell.env("HOME") + "/.cache/youtube-captions.last"
    printErrors: false
    onLoadFailed: {
      root.lastTitle = ""
      root.lastUri = ""
    }
    onLoaded: {
      const fields = text().replace(/\n$/, "").split("\t")
      const valid = fields.length === 4 && fields[0] !== "" && fields[1] !== ""
        && fields[2].length <= 16384
        && /^obsidian:\/\/open\?vault=METJM&file=(?:[A-Za-z0-9._~-]|%[0-9A-Fa-f]{2})+$/.test(fields[2])
        && /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/.test(fields[3])
      root.lastTitle = valid ? fields[0].slice(0, 512) : ""
      root.lastUri = valid ? fields[2] : ""
    }
  }

  Process {
    id: openNote
    command: ["xdg-open", root.lastUri]
  }

  component PlainLabel: Text {
    textFormat: Text.PlainText
    color: root.foreground
    font.family: root.fontFamily
    font.pixelSize: Style.font.caption
  }

  component SectionLabel: PanelSectionHeader {
    foreground: root.foreground
    fontFamily: root.fontFamily
  }

  component Divider: PanelSeparator {
    foreground: root.foreground
  }

  component ActionButton: Button {
    foreground: root.foreground
    fontFamily: root.fontFamily
    fontSize: Style.font.caption
    horizontalPadding: Style.spacing.xs
    verticalPadding: Style.spacing.controlPaddingY
    bordered: true
  }

  KeyboardPanel {
    id: panel
    anchorItem: root.anchorItem
    owner: root.hostWidget || root
    bar: root.bar
    open: root.opened
    focusTarget: panel.loadedContent
    contentWidth: panel.fittedContentWidth(Style.space(440))
    contentHeight: panel.fittedContentHeight(panel.loadedContentHeight, Style.space(980))

    content: PanelKeyCatcher {
      anchors.fill: parent
      implicitHeight: body.implicitHeight
      onCloseRequested: root.close()
      onTabRequested: function(direction) { root.switchPanel(direction) }

      Controls.ScrollView {
        id: scrollArea
        anchors.fill: parent
        clip: true
        Controls.ScrollBar.horizontal.policy: Controls.ScrollBar.AlwaysOff
        Controls.ScrollBar.vertical.policy: body.implicitHeight > height ? Controls.ScrollBar.AsNeeded : Controls.ScrollBar.AlwaysOff

        Column {
          id: body
          width: scrollArea.availableWidth
          spacing: Style.space(14)

          Column {
            width: parent.width
            spacing: Style.space(2)

            PlainLabel {
              text: "YouTube Captions"
              font.pixelSize: Style.font.title
              font.bold: true
            }

            PlainLabel {
              width: parent.width
              text: (root.running ? (root.stageLabel || "Working") + "…" + root.queueSuffix : "Ready").toUpperCase()
              color: Qt.darker(root.foreground, 1.4)
              font.bold: true
              font.letterSpacing: 1.2
              elide: Text.ElideRight
            }
          }

          Divider {}

          Column {
            width: parent.width
            spacing: Style.space(10)

            SectionLabel { text: "Video URL" }

            TextField {
              id: urlField
              width: parent.width
              placeholderText: "Leave blank to use the current browser video"
              foreground: root.foreground
              font.family: root.fontFamily
              maximumLength: 4096
              enabled: !root.running
              onAccepted: if (root.hostWidget) root.hostWidget.summarise(text)
            }

            Row {
              spacing: Style.spacing.xs
              enabled: !root.running && !!root.hostWidget

              ActionButton {
                text: "Paste"
                onClicked: urlField.text = Quickshell.clipboardText.trim()
              }

              ActionButton {
                text: "Summarise"
                selected: true
                onClicked: root.hostWidget.summarise(urlField.text)
              }
            }
          }

          Divider { visible: root.running }

          Column {
            width: parent.width
            visible: root.running
            spacing: Style.space(10)

            SectionLabel { text: "Progress" }

            PlainLabel {
              width: parent.width
              visible: root.videoUrl !== ""
              text: root.videoUrl
              color: Qt.darker(root.foreground, 1.4)
              elide: Text.ElideRight
            }

            Column {
              width: parent.width
              spacing: Style.space(8)

              Repeater {
                model: root.steps
                delegate: Row {
                  id: step
                  required property var modelData
                  spacing: Style.space(8)
                  readonly property bool done: root.stageRank > modelData.rank
                  readonly property bool current: root.stageRank === modelData.rank
                  opacity: current ? 1 : done ? 0.8 : 0.45

                  PlainLabel {
                    width: Style.space(18)
                    text: step.done ? "✓" : step.current ? step.modelData.icon : "·"
                  }

                  PlainLabel {
                    text: step.modelData.label
                    font.bold: step.current
                  }
                }
              }
            }

            ActionButton {
              text: "Stop"
              foreground: Color.urgent
              enabled: !!root.hostWidget
              onClicked: root.hostWidget.stop()
            }
          }

          Divider {}

          Column {
            width: parent.width
            spacing: Style.space(10)

            SectionLabel { text: "Last summary" }

            PlainLabel {
              width: parent.width
              text: root.lastTitle || "No summary yet"
              color: root.lastUri ? root.foreground : Qt.darker(root.foreground, 1.4)
              font.pixelSize: Style.font.body
              elide: Text.ElideRight
            }

            Row {
              spacing: Style.spacing.xs
              visible: root.lastUri !== ""

              ActionButton {
                text: "Open in Obsidian"
                selected: true
                onClicked: openNote.running = true
              }

              ActionButton {
                text: "Copy link"
                onClicked: Quickshell.clipboardText = root.lastUri
              }
            }
          }

          Item { width: parent.width; height: Style.space(4) }
        }
      }
    }
  }
}
