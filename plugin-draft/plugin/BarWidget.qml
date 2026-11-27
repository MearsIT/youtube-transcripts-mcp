import QtQuick
import Quickshell
import Quickshell.Io
import qs.Commons
import qs.Ui

// One-click YouTube transcript capture.
//
// Press: read the current video URL from the CDP-enabled YouTube web app,
// then hand it to the background Claude pipeline. The icon tracks the stage
// the pipeline has reached (⬇️ 🧹 📖 🧠 ✍️); clicking while a run is in
// flight opens a panel with the full step list, so progress does not depend
// on happening to watch the bar.
BarWidget {
  id: root
  Translations { id: strings; directory: Qt.resolvedUrl("i18n") }

  moduleName: "youtube-captions"

  // "idle" | "processing" | "error"
  property string runState: "idle"

  // FIFO of resolved URLs queued behind the active run.
  property var queue: []
  readonly property int queueCount: root.queue.length
  readonly property string progressStatus: {
    const key = stageRank === 8 && stageIcon === "⚠️" ? "stage.failed" : "stage." + stageRank
    const status = stageRank >= 1 && stageRank <= 8
      ? strings.t("status.running").arg(strings.t(key)) : strings.t("working")
    return queueCount > 0 ? strings.t("status.queue").arg(status).arg(
      strings.tn("queue", queueCount).arg(I18n.formatNumber(queueCount))) : status
  }

  // FIFO of pending extraction intents: false = start pipelineProc on
  // success (the activating press), true = append the resolved URL to
  // queue instead. Every capture() press — including the first — goes
  // through this FIFO so no two presses can ever race urlProc.
  property var extractIntents: []
  property bool extracting: false
  // Carries which intent urlProc.onStreamFinished just consumed to
  // urlProc.onExited, which fires after onStreamFinished has already
  // shifted extractIntents and so can no longer read extractIntents[0]
  // for the run that just finished.
  property bool lastExtractWasQueuing: false

  // Parsed from the stage file. Line 1 is "<icon>\t<label>\t<rank>",
  // line 2 the video URL.
  property string stageIcon: ""
  property int stageRank: 0
  property string videoUrl: ""

  // Scripts ship inside the plugin directory.
  readonly property string scriptDir: {
    var u = Qt.resolvedUrl(".").toString()
    return u.startsWith("file://") ? u.substring(7) : u
  }

  function script(name) { return scriptDir + "scripts/" + name }

  readonly property string statusPath: Quickshell.env("HOME") + "/.cache/youtube-captions.status"

  function clearStage() {
    root.stageIcon = ""
    root.stageRank = 0
    root.videoUrl = ""
  }

  function parseStage(content) {
    var lines = String(content || "").split("\n")
    var fields = (lines[0] || "").split("\t")
    if (fields.length < 3 || fields[0] === "") { root.clearStage(); return }
    root.stageIcon = fields[0]
    root.stageRank = parseInt(fields[2]) || 0
    root.videoUrl = lines.length > 1 ? lines[1].trim() : ""
  }

  FileView {
    id: stageFile
    path: root.statusPath
    printErrors: false
    onLoadFailed: root.clearStage()
    onLoaded: root.parseStage(text())
  }

  // Polled rather than watched. FileView's watch cannot attach to a file that
  // does not exist yet — the stage file is created only once a run starts —
  // and each update replaces it by rename, which drops a watch on the old
  // inode. Re-reading by path sidesteps both, and only while a run is live.
  Timer {
    running: root.runState === "processing"
    interval: 400
    repeat: true
    triggeredOnStart: true
    onTriggered: stageFile.reload()
  }

  function notifyFailure(cause, detail) {
    failureProc.command = [root.script("notify-failure.sh"), cause, detail || ""]
    failureProc.running = true
  }

  function fail(cause, detail) {
    root.runState = "error"
    errorTimer.restart()
    root.notifyFailure(cause, detail)
  }

  // Pops the next queued URL and starts pipelineProc for it. Shared by the
  // two places a run can hand off to the next queued one: the activating
  // request's own extraction failing (urlProc.onExited) and the active
  // pipeline finishing (pipelineProc.onExited). Returns false when the
  // queue is empty, so pipelineProc.onExited can fall through to its own
  // idle/error transition.
  function startNextQueuedPipeline() {
    if (root.queue.length === 0) return false
    var nextUrl = root.queue[0]
    root.queue = root.queue.slice(1)
    root.runState = "processing"
    root.clearStage()
    pipelineProc.command = [root.script("process-youtube-url.sh"), nextUrl]
    pipelineProc.running = true
    return true
  }

  // Enqueues an extraction intent and lets startNextExtraction() drive
  // urlProc; never touches urlProc.running directly, so a press arriving
  // while an extraction is already in flight can't race it.
  function capture() {
    if (root.runState === "processing") {
      root.extractIntents = root.extractIntents.concat([true])
    } else {
      // Not just "idle": a press during the brief "error" window is a
      // fresh activation too, matching the pre-queue behavior of letting
      // any non-active press straight through — only an actually-running
      // capture queues behind it.
      root.clearStage()
      root.runState = "processing"
      root.extractIntents = root.extractIntents.concat([false])
    }
    root.startNextExtraction()
  }

  function summarise(input) {
    if (root.runState === "processing" || root.extracting || pipelineProc.running || root.queueCount > 0) return
    var url = input.trim()
    if (url === "") {
      root.capture()
      return
    }
    root.clearStage()
    root.runState = "processing"
    pipelineProc.command = [root.script("process-youtube-url.sh"), url]
    pipelineProc.running = true
  }

  function startNextExtraction() {
    if (root.extracting || root.extractIntents.length === 0) return
    root.extracting = true
    urlProc.running = true
  }

  function stop() {
    urlProc.running = false
    pipelineProc.running = false
    root.queue = []
    root.extractIntents = []
    root.extracting = false
    // Reset so a kill-in-flight urlProc whose onExited fires after stop()
    // (its onStreamFinished never ran to refresh this from the now-empty
    // extractIntents) can't fire a bogus failure notification for a run
    // the user just deliberately stopped.
    root.lastExtractWasQueuing = false
    root.clearStage()
    root.runState = "idle"
  }

  // ---- Panel wiring (mirrors the first-party panel-bearing widgets) ----
  function injectPanel() {
    var target = panelLoader.item
    if (!target) return
    if ("bar" in target) target.bar = root.bar
    if ("settings" in target) target.settings = root.settings
    if ("anchorItem" in target) target.anchorItem = button
    if ("hostWidget" in target) target.hostWidget = root
  }

  readonly property bool opened: panelLoader.item ? panelLoader.item.opened === true : false
  readonly property bool popoutSwitchClosing: panelLoader.item ? panelLoader.item.popoutSwitchClosing === true : false

  function open() { if (panelLoader.item) panelLoader.item.openFromHotkey() }
  function close() { if (panelLoader.item) panelLoader.item.close() }
  function togglePanel() { if (panelLoader.item) panelLoader.item.toggle() }
  function closeForPopoutSwitch() { if (panelLoader.item) panelLoader.item.closeForPopoutSwitch() }

  onBarChanged: injectPanel()
  onSettingsChanged: injectPanel()

  Loader {
    id: panelLoader
    active: true
    source: Qt.resolvedUrl("Panel.qml")
    visible: false
    onLoaded: {
      root.injectPanel()
      Qt.callLater(root.injectPanel)
    }
  }

  Binding {
    target: panelLoader.item
    property: "stageRank"
    value: root.stageRank
    when: panelLoader.item !== null
  }

  Binding {
    target: panelLoader.item
    property: "stageLabel"
    value: root.progressStatus
    when: panelLoader.item !== null
  }

  Binding {
    target: panelLoader.item
    property: "videoUrl"
    value: root.videoUrl
    when: panelLoader.item !== null
  }

  Binding {
    target: panelLoader.item
    property: "running"
    value: root.runState === "processing"
    when: panelLoader.item !== null
  }

  implicitWidth: button.implicitWidth
  implicitHeight: button.implicitHeight

  IpcHandler {
    target: "youtube-captions"

    function run(): void { root.capture() }
  }

  // Step 1: extract the URL. Exit codes: 0 ok, 2 port unreachable, 3 no video.
  // Driven only by startNextExtraction() — never set .running directly from
  // capture(), since a press arriving before this resolves would otherwise
  // be a no-op (Process.running is a no-op when set true while already
  // true) and corrupt whichever extraction is actually in flight.
  Process {
    id: urlProc
    command: [root.script("get-youtube-url.sh")]
    stdout: StdioCollector {
      onStreamFinished: {
        // Read before shifting: this is the intent the extraction that just
        // finished was for, never the next one still waiting behind it.
        var queuing = root.extractIntents[0]
        root.lastExtractWasQueuing = queuing
        root.extractIntents = root.extractIntents.slice(1)

        var url = this.text.trim()
        if (url !== "") {
          if (queuing) {
            root.queue = root.queue.concat([url])
            // Nothing is actually running to drain this later (the
            // activating request's own extraction can have already failed
            // while this one was still in flight behind it) — start it now
            // rather than leaving it stranded until an unrelated later
            // capture happens to flush the queue.
            if (root.runState !== "processing") root.startNextQueuedPipeline()
          } else {
            pipelineProc.command = [root.script("process-youtube-url.sh"), url]
            pipelineProc.running = true
            // process-youtube-url blocks until the note lands or the watcher
            // times out; its own notifications fire from here.
          }
        }
        // An empty url is a failure; onExited below reports it, since only
        // onExited has the exit code needed to tell "port" from "no-video".
      }
    }
    onExited: function(exitCode, status) {
      // extracting clears here, not in onStreamFinished above: only onExited
      // proves urlProc has actually finished and is safe to re-trigger.
      // Clearing it earlier would let startNextExtraction() below set
      // urlProc.running = true again while the process is still exiting —
      // Process.running is a no-op when set true while already true, so
      // that would silently drop the next queued extraction.
      root.extracting = false
      if (exitCode !== 0) {
        const cause = exitCode === 2 ? "port" : "no-video"
        if (root.lastExtractWasQueuing) {
          root.notifyFailure(cause, "")
        } else if (root.runState === "processing") {
          root.fail(cause, "")
          // The activating request's own extraction failed, but a later
          // press may have already queued a resolved URL behind it — don't
          // leave that queued URL stranded with nothing left to start it.
          root.startNextQueuedPipeline()
        }
      }
      root.startNextExtraction()
    }
  }

  // Step 2: the Claude pipeline. It manages its own success/failure
  // notifications; we only track completion for the button state.
  Process {
    id: pipelineProc
    onExited: function(exitCode, status) {
      if (panelLoader.item) panelLoader.item.reloadLastSummary()
      // Check exitCode before draining the queue: a failed run must still
      // flash the error state so it's visible, not get silently papered
      // over by immediately starting the next queued pipeline. errorTimer
      // drains the queue itself once the error flash expires.
      if (exitCode !== 0) {
        root.runState = "error"
        root.clearStage()
        errorTimer.restart()
        return
      }
      if (root.startNextQueuedPipeline()) return
      root.runState = "idle"
      root.clearStage()
    }
  }

  Process {
    id: failureProc
  }

  Timer {
    id: errorTimer
    interval: 3000
    onTriggered: {
      // Drain any queued item once the error flash has had its moment,
      // instead of going idle and stranding it — mirrors the immediate
      // drain in urlProc.onExited's own failure branch.
      if (root.runState === "error" && !root.startNextQueuedPipeline()) root.runState = "idle"
    }
  }

  BarIconButton {
    id: button
    anchors.fill: parent
    bar: root.bar
    // While processing, show the live stage icon so the bar reflects which
    // step is running; fall back to the hourglass before the first stage.
    text: root.runState === "processing"
      ? (root.stageIcon !== "" ? root.stageIcon : "⏳")
      : (root.runState === "error" ? "⚠️" : "🎬")
    slotSize: Style.bar.statusSlot
    fontSize: Style.font.caption
    tooltipText: root.runState === "processing"
      ? root.progressStatus
      : strings.t("tooltip.idle")

    onPressed: function(b) {
      root.togglePanel()
    }
  }
}
