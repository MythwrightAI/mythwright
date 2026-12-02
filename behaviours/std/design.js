// std/design: the project's designer makes screens and flows from a
// request, with the project's own library, or changes what a person
// selected on the canvas as they ask; and what it makes comes to them as a
// card to review (D6, `docs/working/design.md`, *Agents*).
//
// Asked (`words`, and `selection` for a change), the request is kept as a
// card of the project's `designs` table, on its board by how it stands,
// and the agent in the role `designer` (or the one named) is asked in the
// words of `design.md`, shown the library (`design.brief`). Its answer is
// files, each in a block of code marked `json` and its path, which are
// checked together as the file route checks a write (`design.check`). A
// file refused is sent back to the agent with the sentence that refused
// it, twice at most; then the card says it failed, and why. Files that
// check are held on the card, beside what each was when it was asked:
// nothing is written until the card is accepted.
//
// Applied again with a `verdict` on the card (`ask`): `accept` lands the
// files, each merged by node id over what a person did to it meanwhile,
// the person's change kept where both changed one node, which the card
// then says (`design.land`); `changes` asks the agent again with the
// person's words and what it answered; `reject` leaves every file as it is.
//
//   mw design ask shop "a sign-in flow for the shop, phone and desktop"
//   mw apply std/design --project shop --param words='…' --param selection=design/screens/home.json#cta
//   mw design accept shop-designs-1

var TABLE = "designs";
// How many times a refused answer is sent back before the card says it failed, where `retries` says nothing.
var RETRIES = 2;

// What the cases are made of.
var SCREEN = '{ "name": "sign-in", "device": "phone", "root": { "id": "root", "kind": "frame" } }';
var ANSWER = "Here it is.\n```json design/screens/sign-in.json\n" + SCREEN + "\n```\n";
var BRIEF = { components: "- `button`", screens: "There are no screens yet.", tokens: "{}", canvas: "", files: "", selection: "", involved: [] };

var meta = {
  name: "std/design",
  version: 1,
  takes: [
    { name: "words", kind: "text", default: "", says: "What is asked for: new screens and flows, or a change to what is selected." },
    { name: "selection", kind: "list", default: [], says: "The nodes selected, where a change to them is asked: each `<file>#<path>` (`design/screens/sign-in.json#submit`)." },
    { name: "role", kind: "text", default: "designer", says: "The role of the project's agent that is asked: its designer unless another is said." },
    { name: "agent", kind: "text", default: "", says: "The agent asked, by its name, in place of the role's." },
    { name: "ask", kind: "text", default: "", says: "The card a verdict is on, by its id (`shop-designs-1`)." },
    { name: "verdict", kind: "text", default: "", says: "What is done with the card's files: `accept` (they land), `changes` (the agent is asked again with `words`) or `reject` (nothing is written)." },
    { name: "asked_at", kind: "number", default: 0, says: "When it was asked, which its card keeps, so that whoever asked finds it." },
    { name: "retries", kind: "number", default: 2, says: "How many times an answer whose files are refused is sent back to its agent before the card says it failed." },
    { name: "within", kind: "text", default: "30m", says: "How long the agent's turn may take before it is stopped and asked what it has done, as `30m`." },
  ],
  does: ["collection.ensure", "record.add", "record.get", "record.update", "design.brief", "text.put", "agent.task", "design.check", "design.land"],
  holds: ["agents", "records", "projects"],
  ends: ["review", "failed", "accepted", "rejected", "refused"],
  cases: [
    {
      name: "a request is kept as a card being made, and the designer is shown the library and asked",
      view: { about: about({}), done: made([]) },
      answer: { do: [
        { key: "table", must: true, do: "collection.ensure", with: table() },
        { key: "card", must: true, do: "record.add", with: { collection: TABLE, fields: {
          title: "A sign-in flow, phone and desktop", words: "A sign-in flow, phone and desktop", kind: "screens", status: "making",
          stage: "Asking the designer", agent: "designer", selection: [], screens: [], files: "", why: "", said: "", changes: "", turns: 1, asked_at: 7,
        } } },
        { key: "brief", must: true, do: "design.brief", with: { files: [], selection: [] } },
        { key: "asks-1", must: true, do: "text.put", with: { parts: [asked("screens", [], [])] } },
        { key: "turn-1", must: true, do: "agent.task", with: { slot: "", role: "designer", prompt: "Make it.", if_available: true, asking: "design-shop-designs-1-1", within: "30m" } },
      ] },
    },
    {
      name: "files that check are held on the card for review, beside what each was",
      view: { about: about({}), done: made([
        { key: "turn-1", do: "agent.task", status: "ended", output: { available: true, slot: "shop-designer", reply: ANSWER } },
        { key: "check-1", do: "design.check", status: "ended", output: { ok: true, files: [{ path: "design/screens/sign-in.json", before: null, after: SCREEN }] } },
        { key: "held", do: "record.update", status: "ended", output: {} },
      ]) },
      answer: { end: "review", said: { card: "shop-designs-1", files: 1 } },
    },
    {
      name: "the files are taken from the answer and checked, and held with the agent's words",
      view: { about: about({}), done: made([
        { key: "turn-1", do: "agent.task", status: "ended", output: { available: true, slot: "shop-designer", reply: ANSWER } },
        { key: "check-1", do: "design.check", status: "ended", output: { ok: true, files: [{ path: "design/screens/sign-in.json", before: null, after: SCREEN }] } },
      ]) },
      answer: { do: asking(1).concat([
        { key: "check-1", must: true, do: "design.check", with: { files: [{ path: "design/screens/sign-in.json", text: SCREEN }] } },
        { key: "held", must: true, do: "record.update", with: { id: "shop-designs-1", fields: {
          status: "review", stage: "", agent: "shop-designer", why: "", said: "Here it is.", screens: ["sign-in"],
          files: JSON.stringify([{ path: "design/screens/sign-in.json", before: null, after: SCREEN }]),
        } } },
      ]) },
    },
    {
      name: "a refused file goes back to the agent with its sentence for one more turn",
      view: { about: about({}), done: made([
        { key: "turn-1", do: "agent.task", status: "ended", output: { available: true, slot: "shop-designer", reply: ANSWER } },
        { key: "check-1", do: "design.check", status: "ended", output: { ok: false, path: "design/screens/sign-in.json", why: "The node `go` names `{color.nope}`, which is no token." } },
      ]) },
      answer: { do: asking(1).concat([
        { key: "check-1", must: true, do: "design.check", with: { files: [{ path: "design/screens/sign-in.json", text: SCREEN }] } },
        { key: "again-2", must: true, do: "record.update", with: { id: "shop-designs-1", fields: {
          stage: "Asking again: `design/screens/sign-in.json` was refused", why: "The node `go` names `{color.nope}`, which is no token.", turns: 2,
        } } },
      ]) },
    },
    {
      name: "the second asking says what was refused and why",
      view: { about: about({}), done: made([
        { key: "turn-1", do: "agent.task", status: "ended", output: { available: true, slot: "shop-designer", reply: ANSWER } },
        { key: "check-1", do: "design.check", status: "ended", output: { ok: false, path: "design/screens/sign-in.json", why: "Not so." } },
        { key: "again-2", do: "record.update", status: "ended", output: {} },
      ]) },
      answer: { do: asking(1).concat([
        { key: "check-1", must: true, do: "design.check", with: { files: [{ path: "design/screens/sign-in.json", text: SCREEN }] } },
        { key: "again-2", must: true, do: "record.update", with: { id: "shop-designs-1", fields: { stage: "Asking again: `design/screens/sign-in.json` was refused", why: "Not so.", turns: 2 } } },
        { key: "asks-2", must: true, do: "text.put", with: { parts: [asked("screens", [], [{ from: "design/refused.md", with: { path: "design/screens/sign-in.json", why: "Not so." } }])] } },
        { key: "turn-2", must: true, do: "agent.task", with: { slot: "", role: "designer", prompt: "Again.", if_available: true, asking: "design-shop-designs-1-2", within: "30m" } },
      ]) },
    },
    {
      name: "refused after two more turns, the card says it failed with the sentence",
      view: { about: about({}), done: made(refusedThrice()) },
      answer: { do: refusedSteps().concat([
        { key: "failed", must: true, do: "record.update", with: { id: "shop-designs-1", fields: { status: "failed", stage: "", why: "`design/screens/sign-in.json` was refused: Not so." } } },
      ]) },
    },
    {
      name: "refused with no more turns to give, as `retries` says, the card says it failed, its turn as long as `within` says",
      view: { about: about({ retries: 0, within: "5m" }), done: made([
        { key: "turn-1", do: "agent.task", status: "ended", output: { available: true, slot: "shop-designer", reply: ANSWER } },
        { key: "check-1", do: "design.check", status: "ended", output: { ok: false, path: "design/screens/sign-in.json", why: "Not so." } },
      ]) },
      answer: { do: lasting(asking(1), "5m").concat([
        { key: "check-1", must: true, do: "design.check", with: { files: [{ path: "design/screens/sign-in.json", text: SCREEN }] } },
        { key: "failed", must: true, do: "record.update", with: { id: "shop-designs-1", fields: { status: "failed", stage: "", why: "`design/screens/sign-in.json` was refused: Not so." } } },
      ]) },
    },
    {
      name: "with no designer, the card says so",
      view: { about: about({}), done: made([{ key: "turn-1", do: "agent.task", status: "ended", output: { available: false } }]) },
      answer: { do: asking(1).concat([
        { key: "failed", must: true, do: "record.update", with: { id: "shop-designs-1", fields: { status: "failed", stage: "",
          why: "This project has no designer to ask: give it an agent in the role `designer`, or ask one by its name." } } },
      ]) },
    },
    {
      name: "a change to what is selected is asked with the selection and its files",
      view: { about: about({ selection: ["design/screens/home.json#cta"], words: "Use the brand colour" }), done: [
        { key: "table", do: "collection.ensure", status: "ended", output: {} },
        { key: "card", do: "record.add", status: "ended", output: { id: "shop-designs-2" } },
      ] },
      answer: { do: [
        { key: "table", must: true, do: "collection.ensure", with: table() },
        { key: "card", must: true, do: "record.add", with: { collection: TABLE, fields: {
          title: "Use the brand colour", words: "Use the brand colour", kind: "change", status: "making", stage: "Asking the designer", agent: "designer",
          selection: ["design/screens/home.json#cta"], screens: ["home"], files: "", why: "", said: "", changes: "", turns: 1, asked_at: 7,
        } } },
        { key: "brief", must: true, do: "design.brief", with: { files: [], selection: ["design/screens/home.json#cta"] } },
      ] },
    },
    {
      name: "accepted, the files land and the card says whose change was kept",
      view: { about: about({ verdict: "accept", ask: "shop-designs-1" }), done: [
        { key: "card", do: "record.get", status: "ended", output: { data: { status: "review", files: JSON.stringify([{ path: "design/screens/sign-in.json", before: SCREEN, after: SCREEN }]) } } },
        { key: "land", do: "design.land", status: "ended", output: { ok: true, written: ["design/screens/sign-in.json"], kept: [{ path: "design/screens/sign-in.json", what: "go" }] } },
      ] },
      answer: { do: [
        { key: "card", must: true, do: "record.get", with: { id: "shop-designs-1" } },
        { key: "land", must: true, do: "design.land", with: { files: [{ path: "design/screens/sign-in.json", before: SCREEN, after: SCREEN }] } },
        { key: "landed", must: true, do: "record.update", with: { id: "shop-designs-1", fields: { status: "accepted", stage: "", why: "",
          said: "Landed 1 file. You and the designer both changed `go` in design/screens/sign-in.json: your change was kept." } } },
      ] },
    },
    {
      name: "a landing refused leaves the card in review, saying why",
      view: { about: about({ verdict: "accept", ask: "shop-designs-1" }), done: [
        { key: "card", do: "record.get", status: "ended", output: { data: { status: "review", files: "[]" } } },
        { key: "land", do: "design.land", status: "ended", output: { ok: false, path: "design/canvas.json", why: "No." } },
        { key: "landed", do: "record.update", status: "ended", output: {} },
      ] },
      answer: { end: "refused" },
    },
    {
      name: "rejected, nothing is written and the card says so",
      view: { about: about({ verdict: "reject", ask: "shop-designs-1" }), done: [
        { key: "card", do: "record.get", status: "ended", output: { data: { status: "review", files: "[]" } } },
      ] },
      answer: { do: [
        { key: "card", must: true, do: "record.get", with: { id: "shop-designs-1" } },
        { key: "rejected", must: true, do: "record.update", with: { id: "shop-designs-1", fields: { status: "rejected", stage: "", why: "" } } },
      ] },
    },
    {
      name: "a verdict on a card that is not in review does nothing",
      view: { about: about({ verdict: "accept", ask: "shop-designs-1" }), done: [
        { key: "card", do: "record.get", status: "ended", output: { data: { status: "accepted", files: "[]" } } },
      ] },
      answer: { end: "refused", said: { card: "shop-designs-1", why: "shop-designs-1 is not waiting for review: it is accepted." } },
    },
    {
      name: "changes asked for take another turn with the words and what was answered",
      view: { about: about({ verdict: "changes", ask: "shop-designs-1", words: "Bigger" }), done: [
        { key: "card", do: "record.get", status: "ended", output: { data: { status: "review", kind: "screens", words: "A sign-in flow", selection: [], turns: 1,
          files: JSON.stringify([{ path: "design/screens/sign-in.json", before: null, after: SCREEN }]) } } },
        { key: "making", do: "record.update", status: "ended", output: {} },
        { key: "brief", do: "design.brief", status: "ended", output: BRIEF },
      ] },
      answer: { do: [
        { key: "card", must: true, do: "record.get", with: { id: "shop-designs-1" } },
        { key: "making", must: true, do: "record.update", with: { id: "shop-designs-1", fields: { status: "making", stage: "Asking the designer for changes", changes: "Bigger", why: "", turns: 2 } } },
        { key: "brief", must: true, do: "design.brief", with: { files: ["design/screens/sign-in.json"], selection: [] } },
        { key: "asks-2", must: true, do: "text.put", with: { parts: [asked("screens", [{ from: "design/changes.md", with: {
          asked: "Bigger", before: "```json design/screens/sign-in.json\n" + SCREEN + "\n```" } }], [], "A sign-in flow")] } },
      ] },
    },
  ],
};


// A case's settings, with what is changed.
function about(more) {
  var all = { project: "shop", words: "A sign-in flow, phone and desktop", selection: [], role: "designer", agent: "", ask: "", verdict: "", asked_at: 7 };
  for (var key in more) all[key] = more[key];
  return all;
}
// What is decided, each agent's turn lasting `took`.
function lasting(all, took) {
  return all.map(function (one) {
    if (one.do !== "agent.task") return one;
    var with_ = {};
    for (var key in one.with) with_[key] = one.with[key];
    with_.within = took;
    return { key: one.key, must: one.must, do: one.do, with: with_ };
  });
}
// What a new request has done before its first turn, and then `more`.
function made(more) {
  return [
    { key: "table", do: "collection.ensure", status: "ended", output: {} },
    { key: "card", do: "record.add", status: "ended", output: { id: "shop-designs-1" } },
    { key: "brief", do: "design.brief", status: "ended", output: BRIEF },
    { key: "asks-1", do: "text.put", status: "ended", output: { text: "Make it." } },
    { key: "asks-2", do: "text.put", status: "ended", output: { text: "Again." } },
    { key: "asks-3", do: "text.put", status: "ended", output: { text: "Again." } },
  ].concat(more);
}
// The parts a case's request is asked in.
function asked(how, changes, refused, words) {
  return { from: "design.md", with: {
    how: [{ from: how === "change" ? "design/change.md" : "design/screens.md" }], words: words || "A sign-in flow, phone and desktop",
    components: BRIEF.components, tokens: BRIEF.tokens, screens: BRIEF.screens, canvas: BRIEF.canvas, files: [], selection: [],
    changes: changes, refused: refused, formats: [{ from: "design/formats.md" }],
  } };
}
// What is decided of a new request up to its `n`th turn, the turn included.
function asking(n) {
  var all = [
    { key: "table", must: true, do: "collection.ensure", with: table() },
    { key: "card", must: true, do: "record.add", with: { collection: TABLE, fields: {
      title: "A sign-in flow, phone and desktop", words: "A sign-in flow, phone and desktop", kind: "screens", status: "making",
      stage: "Asking the designer", agent: "designer", selection: [], screens: [], files: "", why: "", said: "", changes: "", turns: 1, asked_at: 7,
    } } },
    { key: "brief", must: true, do: "design.brief", with: { files: [], selection: [] } },
    { key: "asks-1", must: true, do: "text.put", with: { parts: [asked("screens", [], [])] } },
    { key: "turn-1", must: true, do: "agent.task", with: { slot: "", role: "designer", prompt: "Make it.", if_available: true, asking: "design-shop-designs-1-1", within: "30m" } },
  ];
  return all.slice(0, n * 5);
}
function refusedThrice() {
  var done = [];
  for (var turn = 1; turn <= 3; turn++) {
    done.push({ key: "turn-" + turn, do: "agent.task", status: "ended", output: { available: true, slot: "shop-designer", reply: ANSWER } });
    done.push({ key: "check-" + turn, do: "design.check", status: "ended", output: { ok: false, path: "design/screens/sign-in.json", why: "Not so." } });
    if (turn < 3) done.push({ key: "again-" + (turn + 1), do: "record.update", status: "ended", output: {} });
  }
  return done;
}
function refusedSteps() {
  var all = asking(1);
  var check = { key: "check-1", must: true, do: "design.check", with: { files: [{ path: "design/screens/sign-in.json", text: SCREEN }] } };
  all.push(check);
  for (var turn = 2; turn <= 3; turn++) {
    all.push({ key: "again-" + turn, must: true, do: "record.update", with: { id: "shop-designs-1", fields: { stage: "Asking again: `design/screens/sign-in.json` was refused", why: "Not so.", turns: turn } } });
    all.push({ key: "asks-" + turn, must: true, do: "text.put", with: { parts: [asked("screens", [], [{ from: "design/refused.md", with: { path: "design/screens/sign-in.json", why: "Not so." } }])] } });
    all.push({ key: "turn-" + turn, must: true, do: "agent.task", with: { slot: "", role: "designer", prompt: "Again.", if_available: true, asking: "design-shop-designs-1-" + turn, within: "30m" } });
    all.push({ key: "check-" + turn, must: true, do: "design.check", with: { files: [{ path: "design/screens/sign-in.json", text: SCREEN }] } });
  }
  return all;
}

// The table the requests are kept in, a card each, on a board by how each stands.
function table() {
  return {
    name: TABLE,
    title: "Designs",
    description: "What the project's designer was asked for and made, each to be accepted, changed or rejected.",
    by_hand: false,
    fields: {
      title: { type: "text", required: true },
      words: { type: "text" },
      kind: { type: "choice", of: ["screens", "change"] },
      status: { type: "choice", of: ["making", "review", "accepted", "rejected", "failed"] },
      stage: { type: "text" },
      agent: { type: "text" },
      selection: { type: "list" },
      screens: { type: "list" },
      files: { type: "text" },
      why: { type: "text" },
      said: { type: "text" },
      changes: { type: "text" },
      turns: { type: "number" },
      asked_at: { type: "number" },
    },
    views: { designs: { kind: "board", by: "status", hides: ["files", "selection"] }, all: { kind: "table", hides: ["files"] } },
    history: {
      "record.created": "{actor} asked the designer: {title}",
      "record.updated": "{actor} {changes}",
      "record.commented": "{actor} said: {body}",
      "record.removed": "{actor} took it away",
    },
  };
}

// What a card is called: the request's first line, made short.
function titled(words) {
  var line = String(words || "").split("\n")[0].trim();
  if (!line) return "A design";
  line = line.charAt(0).toUpperCase() + line.slice(1);
  return line.length > 80 ? line.slice(0, 79) + "…" : line;
}

// The frame a file is drawn in on the canvas: a screen by its name, a component as `component:<name>`.
function frameOf(path) {
  var screen = /^design\/screens\/([^\/]+)\.json$/.exec(path);
  if (screen) return screen[1];
  var component = /^design\/components\/([^\/]+)\.json$/.exec(path);
  return component ? "component:" + component[1] : null;
}
function framesOf(paths) {
  var out = [];
  paths.forEach(function (path) {
    var frame = frameOf(path);
    if (frame && out.indexOf(frame) < 0) out.push(frame);
  });
  return out;
}
function fileOfPick(pick) {
  return String(pick).split("#")[0];
}

// The files of an answer: each block of code marked `json` and a path of the design, in the order they come.
function filesIn(reply) {
  var said = String(reply || "");
  var found = [];
  var block = /```json[ \t]+(design\/[^\s`]+)[^\n]*\n([\s\S]*?)```/g;
  var one;
  while ((one = block.exec(said))) {
    var path = one[1];
    var text = one[2].replace(/\s+$/, "");
    found = found.filter(function (file) { return file.path !== path; });
    found.push({ path: path, text: text });
  }
  return found;
}
// What the agent said beside its files.
function wordsOf(reply) {
  var said = String(reply || "").replace(/```[\s\S]*?```/g, "").replace(/\n{3,}/g, "\n\n").trim();
  return said.length > 2000 ? said.slice(0, 1999) + "…" : said;
}
// The files as the agent is shown them again, for changes.
function shownAgain(files) {
  return files.map(function (file) { return "```json " + file.path + "\n" + file.after + "\n```"; }).join("\n\n");
}
function filesOfCard(data) {
  try {
    var all = JSON.parse(data.files || "[]");
    return Array.isArray(all) ? all : [];
  } catch (err) {
    return [];
  }
}
// What a landing says: how many files, and where the person's change was kept.
function landedSays(land) {
  var count = (land.written || []).length;
  var said = "Landed " + count + (count === 1 ? " file." : " files.");
  var kept = land.kept || [];
  if (!kept.length) return said;
  var where = kept.map(function (one) { return "`" + one.what + "` in " + one.path; });
  var both = where.length === 1 ? where[0] : where.slice(0, -1).join(", ") + " and " + where[where.length - 1];
  return said + " You and the designer both changed " + both + ": your change was kept.";
}

function next(view) {
  var about = view.about || {};
  var steps = new Steps(view);
  if (about.verdict && about.verdict !== "changes") return verdict(steps, about);
  return make(steps, about);
}

// Accept or reject: the files land, or nothing is written.
function verdict(steps, about) {
  var card = steps.need("card", "record.get", { id: about.ask });
  if (!card) return steps.answer();
  var data = card.data || {};
  if (data.status !== "review") {
    return { end: "refused", said: { card: about.ask, why: about.ask + " is not waiting for review: it is " + (data.status || "nowhere") + "." } };
  }
  if (about.verdict === "reject") {
    if (!steps.need("rejected", "record.update", { id: about.ask, fields: { status: "rejected", stage: "", why: "" } })) return steps.answer();
    return { end: "rejected" };
  }
  if (about.verdict !== "accept") {
    return { end: "refused", said: { card: about.ask, why: "`" + about.verdict + "` is no verdict: say `accept`, `changes` or `reject`." } };
  }
  var land = steps.need("land", "design.land", { files: filesOfCard(data) });
  if (!land) return steps.answer();
  if (!land.ok) {
    var why = "It could not be landed: `" + land.path + "` " + land.why;
    if (!steps.need("landed", "record.update", { id: about.ask, fields: { why: why } })) return steps.answer();
    return { end: "refused" };
  }
  if (!steps.need("landed", "record.update", { id: about.ask, fields: { status: "accepted", stage: "", why: "", said: landedSays(land) } })) return steps.answer();
  return { end: "accepted" };
}

// A request, or changes asked of one: the agent asked, and asked again with why while a file is refused.
function make(steps, about) {
  var again = about.verdict === "changes";
  var id, data, earlier = [], turns = 1;
  if (again) {
    var card = steps.need("card", "record.get", { id: about.ask });
    if (!card) return steps.answer();
    data = card.data || {};
    if (data.status !== "review") {
      return { end: "refused", said: { card: about.ask, why: about.ask + " is not waiting for review: it is " + (data.status || "nowhere") + "." } };
    }
    id = about.ask;
    earlier = filesOfCard(data);
    turns = (Number(data.turns) || 1) + 1;
    var making = { status: "making", stage: "Asking the designer for changes", changes: about.words, why: "", turns: turns };
    if (!steps.need("making", "record.update", { id: id, fields: making })) return steps.answer();
  } else {
    if (!steps.need("table", "collection.ensure", table())) return steps.answer();
    var selection = about.selection || [];
    data = { words: about.words, kind: selection.length ? "change" : "screens", selection: selection };
    var added = steps.need("card", "record.add", { collection: TABLE, fields: {
      title: titled(about.words), words: about.words, kind: data.kind, status: "making", stage: "Asking the designer",
      agent: about.agent || about.role || "designer", selection: selection, screens: framesOf(selection.map(fileOfPick)),
      files: "", why: "", said: "", changes: "", turns: 1, asked_at: about.asked_at || 0,
    } });
    if (!added) return steps.answer();
    id = added.id;
  }
  var picks = data.selection || [];
  var brief = steps.need("brief", "design.brief", { files: earlier.map(function (file) { return file.path; }), selection: picks });
  if (!brief) return steps.answer();
  var changes = again ? [{ from: "design/changes.md", with: { asked: about.words, before: shownAgain(earlier) } }] : [];
  var refused = [];
  var first = turns;
  var retries = typeof about.retries === "number" ? Math.max(0, Math.floor(about.retries)) : RETRIES;
  for (var turn = first; turn <= first + retries; turn++) {
    if (turn > first) {
      var said = { stage: "Asking again: `" + refused[0].with.path + "` was refused", why: refused[0].with.why, turns: turn };
      if (!steps.need("again-" + turn, "record.update", { id: id, fields: said })) return steps.answer();
    }
    var asks = steps.need("asks-" + turn, "text.put", { parts: [{ from: "design.md", with: {
      how: [{ from: data.kind === "change" ? "design/change.md" : "design/screens.md" }], words: data.words || about.words,
      components: brief.components, tokens: brief.tokens, screens: brief.screens, canvas: brief.canvas,
      files: brief.files ? [{ from: "design/files.md", with: { files: brief.files } }] : [],
      selection: brief.selection ? [{ from: "design/selection.md", with: { selection: brief.selection } }] : [],
      changes: changes, refused: refused, formats: [{ from: "design/formats.md" }],
    } }] });
    if (!asks) return steps.answer();
    var asked = steps.need("turn-" + turn, "agent.task", {
      slot: about.agent || "", role: about.agent ? "" : about.role || "designer", prompt: asks.text, if_available: true,
      asking: "design-" + id + "-" + turn, within: about.within || "30m",
    });
    if (!asked) return steps.answer();
    if (!asked.available) {
      var none = about.agent
        ? "There is no agent called `" + about.agent + "` in this project to ask: ask another."
        : "This project has no " + (about.role || "designer") + " to ask: give it an agent in the role `" + (about.role || "designer") + "`, or ask one by its name.";
      if (!steps.need("failed", "record.update", { id: id, fields: { status: "failed", stage: "", why: none } })) return steps.answer();
      return { end: "failed" };
    }
    var files = filesIn(asked.reply);
    var check = steps.need("check-" + turn, "design.check", { files: files });
    if (!check) return steps.answer();
    if (check.ok) {
      var held = (check.files || []).map(function (file) {
        var before = earlier.filter(function (one) { return one.path === file.path; })[0];
        return { path: file.path, before: before ? before.before : file.before, after: file.after };
      });
      var kept = { status: "review", stage: "", agent: asked.slot || about.agent || about.role, why: "", said: wordsOf(asked.reply),
        screens: framesOf(held.map(function (file) { return file.path; })), files: JSON.stringify(held) };
      if (!steps.need("held", "record.update", { id: id, fields: kept })) return steps.answer();
      return { end: "review", said: { card: id, files: held.length } };
    }
    refused = [{ from: "design/refused.md", with: { path: check.path || "the answer", why: check.why } }];
  }
  var last = refused[0].with;
  var failed = { status: "failed", stage: "", why: "`" + last.path + "` was refused: " + last.why };
  if (!steps.need("failed", "record.update", { id: id, fields: failed })) return steps.answer();
  return { end: "failed" };
}

// What has been decided so far, a step at a time: each decided only once the one before it has settled.
function Steps(view) {
  this.done = {};
  var done = this.done;
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
  this.failing = null;
}
// What it cannot go on without: what it gave, once it has ended; where it fails, the run fails with it (`must`).
Steps.prototype.need = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given || {}, must: true });
  var done = this.done[key];
  if (!done || done.status === "in hand") return null;
  if (done.status === "ended") return done.output || {};
  this.failing = { key: key, why: done.why || "" };
  return null;
};
Steps.prototype.answer = function () {
  if (this.failing) {
    this.decided.push({ key: this.failing.key + "-failed", do: "fail", with: { message: this.failing.why } });
  }
  return { do: this.decided };
};
