.pragma library
// Live status phrases for the panel header. One or two words each.
// Pools are keyed by stage group. The step list stays literal and exact.
var pools = {
  fetch: [
    "Hauling captions", "Netting words", "Reeling in", "Casting about", "Panning",
    "Fishing", "Combing", "Fetching eagerly", "Rummaging", "Sniffing",
    "Tracking", "Scooping up", "Gathering", "Foraging", "Trawling",
    "Raiding", "Beaming", "Siphoning", "Pulling threads", "Unpacking",
    "Harvesting", "Chasing subtitles", "Wrangling", "Hunting", "Collecting",
    "Dredging", "Snagging lines", "Lassoing words", "Hooking", "Scouring",
    "Tapping", "Prospecting", "Fetching, fetching", "Pocketing words", "Bagging captions",
    "Reaching in", "Spooling", "Downloading", "Trundling along", "Digging",
    "Cornering text", "Rounding up", "Plucking", "Dipping in", "Spinning up"
  ],
  start: [
    "Warming up", "Muse waking", "Sharpening pencils", "Stretching", "Cracking knuckles",
    "Rolling sleeves", "Desk clearing", "Tuning in", "Booting brain", "Flexing",
    "Gearing up", "Limbering up", "Lamp lighting", "Finding glasses", "Brewing tea",
    "Finding focus", "Cueing up", "Stirring awake", "Spinning up", "Priming",
    "Tightening laces", "Dusting off", "Taking position", "Settling in", "Opening books",
    "Clearing throat", "Bell ringing", "Pouring coffee", "Winding up", "Powering on",
    "Charging up", "Checking notes", "Squaring papers", "Getting ready", "Loading wits",
    "Counting down", "Fetching pen", "Waking up", "Straightening tie", "Deep breath",
    "Band cueing", "Opening shop", "Lining up", "Starting engines", "Rubbing hands"
  ],
  read: [
    "Skimming", "Squinting", "Absorbing", "Turning pages", "Following along",
    "Reading closely", "Underlining", "Taking in", "Listening hard", "Scanning",
    "Eavesdropping", "Poring over", "Digesting", "Soaking up", "Tracing lines",
    "Catching up", "Noting themes", "Spotting threads", "Nodding along", "Marking up",
    "Chewing", "Gist hunting", "Reading deeply", "Browsing", "Studying",
    "Paying attention", "Making notes", "Clue hunting", "Walking through", "Taking stock",
    "Tuning ears", "Perusing", "Flipping ahead", "Listening in", "Eyeing it",
    "Gathering gist", "Hearing out", "Parsing", "Combing through", "Leafing through",
    "Keeping up", "Sizing up", "Drinking in", "Weighing words", "Looking closely"
  ],
  think: [
    "Percolating", "Simmering", "Distilling", "Mulling", "Pondering",
    "Reducing", "Steeping", "Marinating", "Churning", "Brewing",
    "Ruminating", "Cogitating", "Synthesising", "Condensing", "Boiling down",
    "Connecting dots", "Fermenting", "Musing", "Contemplating", "Weaving",
    "Sifting", "Refining", "Concocting", "Stewing", "Crystallising",
    "Untangling", "Threading ideas", "Chewing", "Pressing", "Clarifying",
    "Whisking", "Curating", "Digesting", "Sorting themes", "Cooking up",
    "Sleeping on", "Kneading", "Tasting", "Cutting fluff", "Pointing",
    "Seasoning", "Settling", "Weighing up", "Shaping thoughts", "Making sense"
  ],
  write: [
    "Penning", "Inking", "Polishing", "Tidying up", "Filing neatly",
    "Drafting", "Typing away", "Setting down", "Scribbling", "Composing",
    "Sketching out", "Formatting", "Smoothing edges", "Dotting i's", "Crossing t's",
    "Tagging", "Titling", "Binding", "Stacking notes", "Shelving",
    "Proofing", "Trimming", "Tucking in", "Lining up", "Wrapping up",
    "Stamping", "Labelling", "Arranging", "Neatening", "Jotting",
    "Committing words", "Laying out", "Penning it", "Filing away", "Bookmarking",
    "Final touches", "Paper bound", "Sealing", "Indexing", "Buffing",
    "Pressing flat", "Sorting out", "Storing safely", "Pinning down", "Signing off"
  ]
}

// Map a stage rank to a pool. Returns "" for stages with no rotation.
function poolFor(rank) {
  if (rank >= 1 && rank <= 3) return "fetch"
  if (rank === 4) return "start"
  if (rank === 5) return "read"
  if (rank === 6) return "think"
  if (rank === 7) return "write"
  return ""
}

// Pick a phrase from the pool for this rank, never the same as `last`.
function pick(rank, last) {
  var name = poolFor(rank)
  if (name === "") return ""
  var list = pools[name]
  var word = last
  for (var i = 0; i < 8 && word === last; i++)
    word = list[Math.floor(Math.random() * list.length)]
  return word
}
