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
//
// Applied with `ask` and `turn` and no verdict, a request whose blueprint
// failed after its designer had answered is taken up again: that turn's
// answer is checked and held on the card as if it had just come, and the
// designer is not asked again (`mw design recover`).

var TABLE = "designs";
// How many times a refused answer is sent back before the card says it failed, where `retries` says nothing.
var RETRIES = 2;

// What the cases are made of.
var SCREEN = '{ "name": "sign-in", "device": "phone", "root": { "id": "root", "kind": "frame" } }';
var ANSWER = "Here it is.\n```json design/screens/sign-in.json\n" + SCREEN + "\n```\n";
var HELD = JSON.stringify([{ path: "design/screens/sign-in.json", before: null, after: SCREEN }]);
var BRIEF = { again: "", components: "- `button`", screens: "There are no screens yet.", tokens: "{}", canvas: "", files: "", selection: "", involved: [] };

var meta = {
  name: "std/design",
  version: 2,
  description: "The project's designer makes screens and flows from a request, or changes what was selected on the canvas, and what it makes comes as a card to review.",
  takes: [
    { name: "words", label: "Instructions", kind: "text", default: "", says: "What is asked for: new screens and flows, or a change to what is selected." },
    { name: "selection", label: "Selection", kind: "list", default: [], says: "The nodes selected, where a change to them is asked: each `<file>#<path>` (`design/screens/sign-in.json#submit`)." },
    { name: "role", label: "Role", kind: "text", default: "designer", says: "The role of the project's agent that is asked: its designer unless another is said." },
    { name: "agent", label: "Agent", kind: "text", default: "", says: "The agent asked, by its name, in place of the role's." },
    { name: "ask", label: "Card to review", kind: "text", default: "", says: "The card a verdict is on, or whose answer is taken up again (`turn`), by its id (`shop-designs-1`)." },
    { name: "verdict", label: "Verdict", choices: ["", "accept", "changes", "reject"], kind: "text", default: "", says: "What is done with the card's files: `accept` (they land), `changes` (the agent is asked again with `words`) or `reject` (nothing is written)." },
    { name: "turn", label: "Turn", kind: "text", default: "", says: "With `ask` and no verdict: a turn of the designer's that has ended, by its id, whose answer is taken up for the card in place of asking again, where what asked it failed after it answered." },
    { name: "asked_at", label: "Asked at", kind: "number", default: 0, says: "When it was asked, which its card keeps, so that whoever asked finds it." },
    { name: "retries", label: "Retries", kind: "number", default: 2, says: "How many times an answer whose files are refused is sent back to its agent before the card says it failed." },
    { name: "within", label: "Time limit", kind: "text", default: "30m", says: "How long the agent's turn may take before it is stopped and asked what it has done, as `30m`." },
  ],
  does: ["collection.ensure", "record.add", "record.get", "record.update", "design.brief", "text.put", "agent.task", "agent.answer", "design.check", "design.land"],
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
        { key: "turn-1", must: true, do: "agent.task", with: { slot: "", role: "designer", prompt: given("asks-1", "text"), if_available: true, asking: "design-shop-designs-1-1", within: "30m" } },
      ] },
    },
    {
      name: "files that check are held on the card for review, beside what each was",
      view: { about: about({}), done: made([
        { key: "turn-1", do: "agent.task", status: "ended", output: { available: true, slot: "shop-designer", reply: ANSWER } },
        { key: "check-1", do: "design.check", status: "ended", output: { ok: true, paths: ["design/screens/sign-in.json"], held: HELD, said: "Here it is." } },
        { key: "held", do: "record.update", status: "ended", output: {} },
      ]) },
      answer: { end: "review", said: { card: "shop-designs-1", files: 1 } },
    },
    {
      name: "the answer is checked and its files held as the check gave them, with the agent's words, none carried here",
      view: { about: about({}), done: made([
        { key: "turn-1", do: "agent.task", status: "ended", output: { available: true, slot: "shop-designer", reply: ANSWER } },
        { key: "check-1", do: "design.check", status: "ended", output: { ok: true, paths: ["design/screens/sign-in.json"], held: HELD, said: "Here it is." } },
      ]) },
      answer: { do: asking(1).concat([
        { key: "check-1", must: true, do: "design.check", with: { reply: given("turn-1", "reply") } },
        { key: "held", must: true, do: "record.update", with: { id: "shop-designs-1", fields: {
          status: "review", stage: "", agent: "shop-designer", why: "", said: "Here it is.", screens: ["sign-in"], files: given("check-1", "held"),
        } } },
      ]) },
    },
    {
      name: "an instance version 1 began, whose check gave its files as a list, holds them as that version did",
      view: { about: about({}), done: made([
        { key: "turn-1", do: "agent.task", status: "ended", output: { available: true, slot: "shop-designer", reply: ANSWER } },
        { key: "check-1", do: "design.check", status: "ended", output: { ok: true, files: [{ path: "design/screens/sign-in.json", before: null, after: SCREEN }] } },
      ]) },
      answer: { do: asking(1).concat([
        { key: "check-1", must: true, do: "design.check", with: { reply: given("turn-1", "reply") } },
        { key: "held", must: true, do: "record.update", with: { id: "shop-designs-1", fields: {
          status: "review", stage: "", agent: "shop-designer", why: "", said: "", screens: ["sign-in"], files: HELD,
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
        { key: "check-1", must: true, do: "design.check", with: { reply: given("turn-1", "reply") } },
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
        { key: "check-1", must: true, do: "design.check", with: { reply: given("turn-1", "reply") } },
        { key: "again-2", must: true, do: "record.update", with: { id: "shop-designs-1", fields: { stage: "Asking again: `design/screens/sign-in.json` was refused", why: "Not so.", turns: 2 } } },
        { key: "asks-2", must: true, do: "text.put", with: { parts: [asked("screens", [], [{ from: "design/refused.md", with: { path: "design/screens/sign-in.json", why: "Not so." } }])] } },
        { key: "turn-2", must: true, do: "agent.task", with: { slot: "", role: "designer", prompt: given("asks-2", "text"), if_available: true, asking: "design-shop-designs-1-2", within: "30m" } },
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
        { key: "check-1", must: true, do: "design.check", with: { reply: given("turn-1", "reply") } },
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
      name: "accepted, the files land as the card holds them and the card says whose change was kept",
      view: { about: about({ verdict: "accept", ask: "shop-designs-1" }), done: [
        { key: "card", do: "record.get", status: "ended", output: { data: { status: "review", files: HELD } } },
        { key: "land", do: "design.land", status: "ended", output: { ok: true, written: ["design/screens/sign-in.json"], kept: [{ path: "design/screens/sign-in.json", what: "go" }] } },
      ] },
      answer: { do: [
        { key: "card", must: true, do: "record.get", with: { id: "shop-designs-1" } },
        { key: "land", must: true, do: "design.land", with: { held: given("card", "data.files") } },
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
      name: "changes asked for take another turn with the words and what was answered, shown again by the brief",
      view: { about: about({ verdict: "changes", ask: "shop-designs-1", words: "Bigger" }), done: [
        { key: "card", do: "record.get", status: "ended", output: { data: { status: "review", kind: "screens", words: "A sign-in flow", selection: [], turns: 1, files: HELD } } },
        { key: "making", do: "record.update", status: "ended", output: {} },
        { key: "brief", do: "design.brief", status: "ended", output: BRIEF },
      ] },
      answer: { do: [
        { key: "card", must: true, do: "record.get", with: { id: "shop-designs-1" } },
        { key: "making", must: true, do: "record.update", with: { id: "shop-designs-1", fields: { status: "making", stage: "Asking the designer for changes", changes: "Bigger", why: "", turns: 2 } } },
        { key: "brief", must: true, do: "design.brief", with: { files: [], selection: [], earlier: given("card", "data.files") } },
        { key: "asks-2", must: true, do: "text.put", with: { parts: [asked("screens", [{ from: "design/changes.md", with: {
          asked: "Bigger", before: given("brief", "again") } }], [], "A sign-in flow")] } },
      ] },
    },
    {
      name: "a request that failed after its designer answered is taken up again from that turn, the designer not asked again",
      view: { about: about({ ask: "shop-designs-1", turn: "turn_1", words: "" }), done: [
        { key: "card", do: "record.get", status: "ended", output: { data: { status: "making", kind: "screens", words: "A whole shop", selection: [], turns: 1, files: "" } } },
        { key: "brief", do: "design.brief", status: "ended", output: BRIEF },
        { key: "turn-1", do: "agent.answer", status: "ended", output: { available: true, slot: "shop-designer", reply: ANSWER } },
      ] },
      answer: { do: [
        { key: "card", must: true, do: "record.get", with: { id: "shop-designs-1" } },
        { key: "brief", must: true, do: "design.brief", with: { files: [], selection: [] } },
        { key: "turn-1", must: true, do: "agent.answer", with: { turn: "turn_1" } },
        { key: "check-1", must: true, do: "design.check", with: { reply: given("turn-1", "reply") } },
      ] },
    },
    {
      name: "a card that is not being made is not taken up again",
      view: { about: about({ ask: "shop-designs-1", turn: "turn_1" }), done: [
        { key: "card", do: "record.get", status: "ended", output: { data: { status: "review", files: HELD } } },
      ] },
      answer: { end: "refused", said: { card: "shop-designs-1", why: "shop-designs-1 is not waiting for its designer: it is review." } },
    },
  ],
};

// What step `key` gave at `at`, passed on whole to an action without being carried here (`behaviour::passed`).
function given(key, at) {
  return { $output: key, at: at };
}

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
    components: given("brief", "components"), tokens: given("brief", "tokens"), screens: given("brief", "screens"), canvas: given("brief", "canvas"),
    files: [], selection: [], changes: changes, refused: refused, formats: [{ from: "design/formats.md" }],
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
    { key: "turn-1", must: true, do: "agent.task", with: { slot: "", role: "designer", prompt: given("asks-1", "text"), if_available: true, asking: "design-shop-designs-1-1", within: "30m" } },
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
  all.push({ key: "check-1", must: true, do: "design.check", with: { reply: given("turn-1", "reply") } });
  for (var turn = 2; turn <= 3; turn++) {
    all.push({ key: "again-" + turn, must: true, do: "record.update", with: { id: "shop-designs-1", fields: { stage: "Asking again: `design/screens/sign-in.json` was refused", why: "Not so.", turns: turn } } });
    all.push({ key: "asks-" + turn, must: true, do: "text.put", with: { parts: [asked("screens", [], [{ from: "design/refused.md", with: { path: "design/screens/sign-in.json", why: "Not so." } }])] } });
    all.push({ key: "turn-" + turn, must: true, do: "agent.task", with: { slot: "", role: "designer", prompt: given("asks-" + turn, "text"), if_available: true, asking: "design-shop-designs-1-" + turn, within: "30m" } });
    all.push({ key: "check-" + turn, must: true, do: "design.check", with: { reply: given("turn-" + turn, "reply") } });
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

// What an instance version 1 began holds, where its check gave the files as a list and not as the card holds them:
// each with what it was when the designer was first asked, where the card held it before. Carried here, as version 1
// carried them; only such an instance, begun before version 2, comes this way.
function heldAsBefore(files, data) {
  var earlier = [];
  try {
    earlier = JSON.parse((data && data.files) || "[]");
  } catch (err) {
    earlier = [];
  }
  return JSON.stringify((files || []).map(function (file) {
    var was = earlier.filter(function (one) { return one.path === file.path; })[0];
    return { path: file.path, before: was ? was.before : file.before, after: file.after };
  }));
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
  var land = steps.need("land", "design.land", { held: given("card", "data.files") });
  if (!land) return steps.answer();
  if (!land.ok) {
    var why = "It could not be landed: `" + land.path + "` " + land.why;
    if (!steps.need("landed", "record.update", { id: about.ask, fields: { why: why } })) return steps.answer();
    return { end: "refused" };
  }
  if (!steps.need("landed", "record.update", { id: about.ask, fields: { status: "accepted", stage: "", why: "", said: landedSays(land) } })) return steps.answer();
  return { end: "accepted" };
}

// A request, or changes asked of one, or a request taken up again from a turn that answered it (`turn`): the agent
// asked, and asked again with why while a file is refused.
function make(steps, about) {
  var again = about.verdict === "changes";
  var taken = !again && !!about.ask && !!about.turn;
  var id, data, turns = 1;
  if (again || taken) {
    var card = steps.need("card", "record.get", { id: about.ask });
    if (!card) return steps.answer();
    data = card.data || {};
    var status = data.status || "nowhere";
    if (again && status !== "review") {
      return { end: "refused", said: { card: about.ask, why: about.ask + " is not waiting for review: it is " + status + "." } };
    }
    if (taken && status !== "making" && status !== "failed") {
      return { end: "refused", said: { card: about.ask, why: about.ask + " is not waiting for its designer: it is " + status + "." } };
    }
    id = about.ask;
    turns = (Number(data.turns) || 1) + (again ? 1 : 0);
    if (again) {
      var making = { status: "making", stage: "Asking the designer for changes", changes: about.words, why: "", turns: turns };
      if (!steps.need("making", "record.update", { id: id, fields: making })) return steps.answer();
    }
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
  // Changes are asked of what the card holds: those files are shown again, and land over what each was first.
  var earlier = (again || taken) && !!data.files && data.files !== "[]";
  var briefed = { files: [], selection: data.selection || [] };
  if (earlier) briefed.earlier = given("card", "data.files");
  var brief = steps.need("brief", "design.brief", briefed);
  if (!brief) return steps.answer();
  var changes = earlier ? [{ from: "design/changes.md", with: { asked: again ? about.words : data.changes || "", before: shownAgain(brief, data) } }] : [];
  var refused = [];
  var first = turns;
  var retries = typeof about.retries === "number" ? Math.max(0, Math.floor(about.retries)) : RETRIES;
  for (var turn = first; turn <= first + retries; turn++) {
    if (turn > first) {
      var said = { stage: "Asking again: `" + refused[0].with.path + "` was refused", why: refused[0].with.why, turns: turn };
      if (!steps.need("again-" + turn, "record.update", { id: id, fields: said })) return steps.answer();
    }
    var asked = taken && turn === first
      ? steps.need("turn-" + turn, "agent.answer", { turn: about.turn })
      : ask(steps, about, data, brief, id, turn, changes, refused);
    if (!asked) return steps.answer();
    if (!asked.available) {
      var none = about.agent
        ? "There is no agent called `" + about.agent + "` in this project to ask: ask another."
        : "This project has no " + (about.role || "designer") + " to ask: give it an agent in the role `" + (about.role || "designer") + "`, or ask one by its name.";
      if (!steps.need("failed", "record.update", { id: id, fields: { status: "failed", stage: "", why: none } })) return steps.answer();
      return { end: "failed" };
    }
    var checking = { reply: given("turn-" + turn, "reply") };
    if (earlier) checking.earlier = given("card", "data.files");
    var check = steps.need("check-" + turn, "design.check", checking);
    if (!check) return steps.answer();
    if (check.ok) {
      var listed = check.held === undefined;
      var paths = listed ? (check.files || []).map(function (file) { return file.path; }) : check.paths || [];
      var kept = { status: "review", stage: "", agent: asked.slot || about.agent || about.role, why: "", said: check.said || "",
        screens: framesOf(paths), files: listed ? heldAsBefore(check.files, data) : given("check-" + turn, "held") };
      if (!steps.need("held", "record.update", { id: id, fields: kept })) return steps.answer();
      return { end: "review", said: { card: id, files: paths.length } };
    }
    refused = [{ from: "design/refused.md", with: { path: check.path || "the answer", why: check.why } }];
  }
  var last = refused[0].with;
  var failed = { status: "failed", stage: "", why: "`" + last.path + "` was refused: " + last.why };
  if (!steps.need("failed", "record.update", { id: id, fields: failed })) return steps.answer();
  return { end: "failed" };
}

// The `turn`th asking of the agent, in the words of `design.md` with what the brief gave: what it answered, once it has.
function ask(steps, about, data, brief, id, turn, changes, refused) {
  var asks = steps.need("asks-" + turn, "text.put", { parts: [{ from: "design.md", with: {
    how: [{ from: data.kind === "change" ? "design/change.md" : "design/screens.md" }], words: data.words || about.words,
    components: given("brief", "components"), tokens: given("brief", "tokens"), screens: given("brief", "screens"), canvas: given("brief", "canvas"),
    files: brief.files ? [{ from: "design/files.md", with: { files: given("brief", "files") } }] : [],
    selection: brief.selection ? [{ from: "design/selection.md", with: { selection: given("brief", "selection") } }] : [],
    changes: changes, refused: refused, formats: [{ from: "design/formats.md" }],
  } }] });
  if (!asks) return null;
  return steps.need("turn-" + turn, "agent.task", {
    slot: about.agent || "", role: about.agent ? "" : about.role || "designer", prompt: given("asks-" + turn, "text"), if_available: true,
    asking: "design-" + id + "-" + turn, within: about.within || "30m",
  });
}

// The files asked to be changed, as the brief shows them again; or, for an instance version 1 began whose brief did not,
// as version 1 showed them, carried here.
function shownAgain(brief, data) {
  if (brief.again !== undefined) return given("brief", "again");
  var earlier = [];
  try {
    earlier = JSON.parse(data.files || "[]");
  } catch (err) {
    earlier = [];
  }
  return earlier.map(function (file) { return "```json " + file.path + "\n" + file.after + "\n```"; }).join("\n\n");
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
