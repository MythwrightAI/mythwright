// std/visualise: one of a project's agents makes a visual of a page, as
// its page asked (`POST /api/pages/<id>/visuals`, `kernel::topics::visual`):
// a short moving picture of a passage that plays like an explainer, or a
// simulation of a real-world scenario that puts a section's ideas to work.
//
// The agent is asked once (`agent.task`): the project's tutor, or the one
// named, in the words of `visualise.md`, in a conversation of the visual's
// own asking (`visual:<page>:<visual>:<asked at>`), by which the page that
// asked follows the turn as it goes: its plan, the page as it is written, what
// it has cost. It answers with one page of HTML,
// which is written as the visual's file (`fs.write`), and the page is told
// how it came out (`topic.visual`): made, or not and why, where there was no
// such agent or its answer held no page. Asked again after a stop, the agent
// is given the turn it had (`asking`).
//
// However else a run of it fails (the agent's turn failing above all: its
// program out of what its account may spend, or signed out), the page is told
// it was not made and why, the first line of what failed (`on_fail`); and
// its instance stopped (`mw stop`, a restart that does not take it up), that
// it was stopped (`stops`). Before 5 neither was said, and a visual whose
// turn failed was said to be made for ever.
//
// Asked for with what to show (`asked`, as `mw page visualise --changes`
// says it, or an agent answering a reply on the page asks), the agent is
// told it (`visualise/asked.md`); before 6 what a new visual was asked
// with was said only of one made again.
//
//   mw apply std/visualise --project learn --param topic=@-topics-3 \
//       --param visual=v1 --param file=visuals/frogs-1.html --param passage='…'

var meta = {
  name: "std/visualise",
  version: 6,
  description: "Has one of a project's agents make a visual of a page: a short moving explainer, or a simulation.",
  takes: [
    { name: "project", kind: "text", says: "The project whose agent is asked, and whose file the visual is." },
    { name: "topic", kind: "text", says: "The page, by its id." },
    { name: "title", kind: "text", default: "", says: "What the page is called." },
    { name: "visual", kind: "text", says: "Which of the page's visuals, by its id (`v1`)." },
    { name: "file", kind: "text", says: "The visual's file, from the top of the project." },
    { name: "kind", kind: "text", default: "passage", says: "What it is of: a `passage`, or a `simulation` of a section's ideas; or `pick`, for the page's writer to name the passages to make visuals of." },
    { name: "passage", kind: "text", default: "", says: "The words it is of." },
    { name: "heading", kind: "text", default: "", says: "The heading of the section it is of." },
    { name: "around", kind: "text", default: "", says: "What is around the passage on the page." },
    { name: "agent", kind: "text", default: "", says: "The agent asked, by its name; the project's tutor where none is named." },
    { name: "asked", kind: "text", default: "", says: "The changes asked for, where it is made again with some; of a new one, what whoever asked for it wants to see." },
    { name: "again", kind: "flag", default: false, says: "Whether it is made again, from the one made before." },
    { name: "shows", kind: "text", default: "", says: "What it is to show and why that helps, where the page's writer named its passage." },
    { name: "have", kind: "number", default: 0, says: "With `pick`: how many visuals the page has, counted against the most its project's setting says (`page-visuals`)." },
    { name: "asked_at", kind: "number", default: 0, says: "When it was asked for, which its outcome says, so that a late answer to an asking since replaced changes nothing." },
    { name: "within", kind: "text", default: "30m", says: "How long the agent's turn may take before it is stopped, as `30m`." },
  ],
  does: ["fs.read", "text.put", "agent.task", "fs.write", "topic.visual", "topic.visualise", "rows.read"],
  holds: ["agents", "records", "projects"],
  ends: ["made", "failed", "picked"],
  // Each kept only while the visual is still being made, as it was asked for then (`asked_at`): a pick, which makes
  // no visual of its own, names none, and the page says nothing of it.
  on_fail: [{ do: "topic.visual", when: "${params.kind != 'pick'}", with: {
    topic: "${params.topic}", visual: "${params.visual}", asked_at: "${params.asked_at}", status: "failed", why: "${run.error}",
  } }],
  stops: [{ do: "topic.visual", when: "${params.kind != 'pick'}", with: {
    topic: "${params.topic}", visual: "${params.visual}", asked_at: "${params.asked_at}", status: "failed", why: "Stopped.",
  } }],
  cases: [
    {
      name: "the tutor is asked, and the page it answers is written and the visual said to be made",
      view: {
        about: about({}),
        done: [
          { key: "asks", do: "text.put", status: "ended", output: { text: "Make it." } },
          { key: "turn", do: "agent.task", status: "ended", output: {
            available: true, slot: "learn-tutor-1", cost_usd: 0.04,
            reply: "Here it is.\n```html\n<!doctype html><title>Grid</title>\n```\nEnjoy.",
          } },
          { key: "write", do: "fs.write", status: "ended", output: { path: "visuals/frogs-1.html" } },
          { key: "made", do: "topic.visual", status: "ended", output: {} },
        ],
      },
      answer: { end: "made" },
    },
    {
      name: "the agent is asked in the words of a passage, the tutor where none is named",
      view: { about: about({}), done: [{ key: "asks", do: "text.put", status: "ended", output: { text: "Make it." } }] },
      answer: { do: [
        { key: "asks", must: true, do: "text.put", with: { parts: [{ from: "visualise.md", with: {
          title: "Frogs", passage: "A frog leaps.", heading: "Leaping", around: "Frogs leap far.", file: "visuals/frogs-1.html",
          how: [{ from: "visualise/passage.md" }], changes: [], shows: [],
        } }] } },
        { key: "turn", must: true, do: "agent.task", with: {
          slot: "", role: "tutor", prompt: "Make it.", if_available: true, asking: "visual-v1", within: "30m",
          thread: "visual:@-topics-3:v1:7",
        } },
      ] },
    },
    {
      name: "the agent's turn lasts as long as `within` says",
      view: { about: about({ within: "5m" }), done: [{ key: "asks", do: "text.put", status: "ended", output: { text: "Make it." } }] },
      answer: { do: [
        { key: "asks", must: true, do: "text.put", with: { parts: [{ from: "visualise.md", with: {
          title: "Frogs", passage: "A frog leaps.", heading: "Leaping", around: "Frogs leap far.", file: "visuals/frogs-1.html",
          how: [{ from: "visualise/passage.md" }], changes: [], shows: [],
        } }] } },
        { key: "turn", must: true, do: "agent.task", with: {
          slot: "", role: "tutor", prompt: "Make it.", if_available: true, asking: "visual-v1", within: "5m",
          thread: "visual:@-topics-3:v1:7",
        } },
      ] },
    },
    {
      name: "a simulation is asked for as one, and changes asked for with what was made before",
      view: {
        about: about({ kind: "simulation", agent: "scout", again: true, asked: "Slower." }),
        done: [{ key: "before", do: "fs.read", status: "ended", output: { exists: true, content: "<p>old</p>" } }],
      },
      answer: { do: [
        { key: "before", must: true, do: "fs.read", with: { path: "visuals/frogs-1.html", missing_ok: true } },
        { key: "asks", must: true, do: "text.put", with: { parts: [{ from: "visualise.md", with: {
          title: "Frogs", passage: "A frog leaps.", heading: "Leaping", around: "Frogs leap far.", file: "visuals/frogs-1.html",
          how: [{ from: "visualise/simulation.md" }],
          changes: [{ from: "visualise/changes.md", with: { asked: "Slower.", before: "<p>old</p>" } }], shows: [],
        } }] } },
      ] },
    },
    {
      name: "a new one asked for with what to show is asked so, with nothing made before to read",
      view: {
        about: about({ kind: "simulation", asked: "Show what happens as load rises." }),
        done: [{ key: "asks", do: "text.put", status: "ended", output: { text: "Make it." } }],
      },
      answer: { do: [
        { key: "asks", must: true, do: "text.put", with: { parts: [{ from: "visualise.md", with: {
          title: "Frogs", passage: "A frog leaps.", heading: "Leaping", around: "Frogs leap far.", file: "visuals/frogs-1.html",
          how: [{ from: "visualise/simulation.md" }],
          changes: [{ from: "visualise/asked.md", with: { asked: "Show what happens as load rises." } }], shows: [],
        } }] } },
        { key: "turn", must: true, do: "agent.task", with: {
          slot: "", role: "tutor", prompt: "Make it.", if_available: true, asking: "visual-v1", within: "30m",
          thread: "visual:@-topics-3:v1:7",
        } },
      ] },
    },
    {
      name: "with no such agent, the visual is said not to be made, and why",
      view: {
        about: about({}),
        done: [
          { key: "asks", do: "text.put", status: "ended", output: { text: "Make it." } },
          { key: "turn", do: "agent.task", status: "ended", output: { available: false } },
        ],
      },
      answer: { do: [
        { key: "asks", must: true, do: "text.put", with: { parts: [{ from: "visualise.md", with: {
          title: "Frogs", passage: "A frog leaps.", heading: "Leaping", around: "Frogs leap far.", file: "visuals/frogs-1.html",
          how: [{ from: "visualise/passage.md" }], changes: [], shows: [],
        } }] } },
        { key: "turn", must: true, do: "agent.task", with: {
          slot: "", role: "tutor", prompt: "Make it.", if_available: true, asking: "visual-v1", within: "30m",
          thread: "visual:@-topics-3:v1:7",
        } },
        { key: "failed", must: true, do: "topic.visual", with: {
          topic: "@-topics-3", visual: "v1", asked_at: 7, status: "failed",
          why: "This project has no tutor to make it: give it an agent in the role `tutor`, or ask one by its name.",
        } },
      ] },
    },
    {
      name: "a turn that fails fails the run, whose failure the page is told of with why (`on_fail`)",
      view: {
        about: about({}),
        done: [
          { key: "asks", do: "text.put", status: "ended", output: { text: "Make it." } },
          { key: "turn", do: "agent.task", status: "failed", why: "learn-tutor-1 could not do it: You have hit your spend limit." },
        ],
      },
      answer: { do: [
        { key: "asks", must: true, do: "text.put", with: { parts: [{ from: "visualise.md", with: {
          title: "Frogs", passage: "A frog leaps.", heading: "Leaping", around: "Frogs leap far.", file: "visuals/frogs-1.html",
          how: [{ from: "visualise/passage.md" }], changes: [], shows: [],
        } }] } },
        { key: "turn", must: true, do: "agent.task", with: {
          slot: "", role: "tutor", prompt: "Make it.", if_available: true, asking: "visual-v1", within: "30m",
          thread: "visual:@-topics-3:v1:7",
        } },
        { key: "turn-failed", do: "fail", with: { message: "learn-tutor-1 could not do it: You have hit your spend limit." } },
      ] },
    },
    {
      name: "an answer that holds no page is said so",
      view: {
        about: about({ agent: "scout" }),
        done: [
          { key: "asks", do: "text.put", status: "ended", output: { text: "Make it." } },
          { key: "turn", do: "agent.task", status: "ended", output: { available: true, slot: "scout", reply: "I would rather not." } },
          { key: "failed", do: "topic.visual", status: "ended", output: {} },
        ],
      },
      answer: { end: "failed" },
    },
    {
      name: "a page's writer is asked to name its passages, and a visual is asked for of each it names, no more than the setting's most less what the page has",
      view: {
        about: about({ kind: "pick", agent: "writer", have: 1, around: "A queue grows.\n\nOne asks forty." }),
        done: [
          { key: "setting", do: "rows.read", status: "ended", output: { rows: [{ id: "learn-page-visuals-1", title: "Visuals picked as a page is written", on: true, most: 3 }] } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Name them." } },
          { key: "turn", do: "agent.task", status: "ended", output: { available: true, slot: "writer", reply:
            "PASSAGE: A queue grows.\nSHOWS: Requests pile up faster than they leave.\n\nPASSAGE: One asks forty.\nSHOWS: A fan-out waits on its slowest.\nPASSAGE: A third.\nSHOWS: Too many." } },
          { key: "visual-1", do: "topic.visualise", status: "ended", output: {} },
        ],
      },
      answer: { do: [
        { key: "setting", must: true, do: "rows.read", with: { project: "learn", collection: "page-visuals", fill: { on: true, most: 3 } } },
        { key: "asks", must: true, do: "text.put", with: { parts: [{ from: "visualise/pick.md", with: {
          title: "Frogs", body: "A queue grows.\n\nOne asks forty.", most: "2",
        } }] } },
        { key: "turn", must: true, do: "agent.task", with: {
          slot: "writer", role: "", prompt: "Name them.", if_available: true, asking: "pick", within: "30m",
          thread: "pick:@-topics-3:7",
        } },
        { key: "visual-1", must: true, do: "topic.visualise", with: {
          topic: "@-topics-3", passage: "A queue grows.", shows: "Requests pile up faster than they leave.",
        } },
        { key: "visual-2", must: true, do: "topic.visualise", with: {
          topic: "@-topics-3", passage: "One asks forty.", shows: "A fan-out waits on its slowest.",
        } },
      ] },
    },
    {
      name: "a writer that names nothing, or no writer there, asks for nothing more",
      view: {
        about: about({ kind: "pick" }),
        done: [
          { key: "setting", do: "rows.read", status: "ended", output: { rows: [] } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Name them." } },
          { key: "turn", do: "agent.task", status: "ended", output: { available: true, slot: "learn-tutor-1", reply: "None of it would." } },
        ],
      },
      answer: { end: "picked" },
    },
    {
      name: "where the setting is off, or the page has its most, the writer is asked nothing",
      view: {
        about: about({ kind: "pick", have: 2 }),
        done: [{ key: "setting", do: "rows.read", status: "ended", output: { rows: [{ id: "learn-page-visuals-1", title: "Visuals picked as a page is written", on: true, most: 2 }] } }],
      },
      answer: { end: "picked" },
    },
    {
      name: "a setting turned off asks for none however few the page has",
      view: {
        about: about({ kind: "pick" }),
        done: [{ key: "setting", do: "rows.read", status: "ended", output: { rows: [{ id: "learn-page-visuals-1", title: "Visuals picked as a page is written", on: false, most: 3 }] } }],
      },
      answer: { end: "picked" },
    },
  ],
};

// A case's settings: those of a passage of a page about frogs, with what is changed.
function about(more) {
  var all = {
    project: "learn", topic: "@-topics-3", title: "Frogs", visual: "v1", file: "visuals/frogs-1.html", kind: "passage",
    passage: "A frog leaps.", heading: "Leaping", around: "Frogs leap far.", agent: "", asked: "", again: false, asked_at: 7,
    shows: "", have: 0,
  };
  for (var key in more) all[key] = more[key];
  return all;
}

// The page an answer holds: in a block of code marked `html`, or else from its `<!doctype` or `<html` to its
// `</html>`; nothing where it holds none.
function pageIn(reply) {
  var said = String(reply || "");
  var fenced = /```html[^\n]*\n([\s\S]*?)```/i.exec(said);
  if (fenced && /<[a-z!]/i.test(fenced[1])) return fenced[1].trim() + "\n";
  var from = said.search(/<!doctype html|<html[\s>]/i);
  if (from < 0) return null;
  var end = said.toLowerCase().lastIndexOf("</html>");
  return (end > from ? said.slice(from, end + 7) : said.slice(from)).trim() + "\n";
}

// The passages a writer named, in the order it named them, at most `most`: each a line `PASSAGE:` with its words and
// the line `SHOWS:` after it; one named twice, or with no words, is passed over.
function picksOf(reply, most) {
  var picks = [];
  var lines = String(reply || "").split("\n");
  for (var i = 0; i < lines.length && picks.length < most; i++) {
    var named = /^\s*passage:\s*(.*)$/i.exec(lines[i]);
    if (!named) continue;
    var passage = named[1].trim();
    var shows = "";
    var next = i + 1 < lines.length ? /^\s*shows:\s*(.*)$/i.exec(lines[i + 1]) : null;
    if (next) shows = next[1].trim();
    if (!passage || picks.some(function (one) { return one.passage === passage; })) continue;
    picks.push({ passage: passage, shows: shows });
  }
  return picks;
}

// The setting's row (`kernel::topics::visual`: `ROW`, `MOST_WRITTEN`) read: none where it is off, never past ten,
// less the visuals the page has.
function pickedAtMost(rows, have) {
  var row = rows.filter(function (one) { return one.title === "Visuals picked as a page is written"; })[0] || rows[0];
  if (row && row.on === false) return 0;
  var most = row && typeof row.most === "number" ? Math.floor(row.most) : 3;
  return Math.max(0, Math.min(most, 10) - have);
}

// A page's writer asked to name the passages to make visuals of, and a visual asked for of each.
function pick(view, about) {
  var steps = new Steps(view);
  // How many at most: what the project's setting says (on, three, where it says nothing), less what the page has.
  var read = steps.need("setting", "rows.read", { project: about.project, collection: "page-visuals", fill: { on: true, most: 3 } });
  if (!read) return steps.answer();
  var most = pickedAtMost(read.rows || [], Number(about.have) || 0);
  if (most === 0) return { end: "picked" };
  var asks = steps.need("asks", "text.put", { parts: [{ from: "visualise/pick.md", with: {
    title: about.title, body: about.around, most: String(most),
  } }] });
  if (!asks) return steps.answer();
  var turn = steps.need("turn", "agent.task", {
    slot: about.agent || "", role: about.agent ? "" : "tutor", prompt: asks.text, if_available: true,
    asking: "pick", within: about.within || "30m", thread: "pick:" + about.topic + ":" + about.asked_at,
  });
  if (!turn) return steps.answer();
  var picks = turn.available ? picksOf(turn.reply, most) : [];
  for (var i = 0; i < picks.length; i++) {
    var one = { topic: about.topic, passage: picks[i].passage, shows: picks[i].shows };
    if (!steps.need("visual-" + (i + 1), "topic.visualise", one)) return steps.answer();
  }
  return { end: "picked" };
}

function next(view) {
  var about = view.about || {};
  if (about.kind === "pick") return pick(view, about);
  var steps = new Steps(view);
  // Made again with changes: what was made before, for the agent to change.
  var before = null;
  if (about.again && about.asked) {
    before = steps.need("before", "fs.read", { path: about.file, missing_ok: true });
    if (!before) return steps.answer();
  }
  var changes = before
    ? [{ from: "visualise/changes.md", with: { asked: about.asked, before: before.exists ? before.content : "" } }]
    : about.asked ? [{ from: "visualise/asked.md", with: { asked: about.asked } }] : [];
  var asks = steps.need("asks", "text.put", { parts: [{ from: "visualise.md", with: {
    title: about.title, passage: about.passage, heading: about.heading, around: about.around, file: about.file,
    how: [{ from: about.kind === "simulation" ? "visualise/simulation.md" : "visualise/passage.md" }], changes: changes,
    shows: about.shows ? [{ from: "visualise/shows.md", with: { shows: about.shows } }] : [],
  } }] });
  if (!asks) return steps.answer();
  var turn = steps.need("turn", "agent.task", {
    slot: about.agent || "", role: about.agent ? "" : "tutor", prompt: asks.text, if_available: true,
    asking: "visual-" + about.visual, within: about.within || "30m",
    // A conversation of this asking's own, which the page that asked knows it by (`ui/src/making.ts`).
    thread: "visual:" + about.topic + ":" + about.visual + ":" + about.asked_at,
  });
  if (!turn) return steps.answer();
  var said = { topic: about.topic, visual: about.visual, asked_at: about.asked_at };
  if (!turn.available) {
    var why = about.agent
      ? "There is no agent called `" + about.agent + "` in this project to make it: ask another."
      : "This project has no tutor to make it: give it an agent in the role `tutor`, or ask one by its name.";
    if (!steps.need("failed", "topic.visual", with_(said, { status: "failed", why: why }))) return steps.answer();
    return { end: "failed" };
  }
  var page = pageIn(turn.reply);
  if (!page) {
    var none = { status: "failed", why: "The agent's answer held no page to show: make it again, or ask another.", slot: turn.slot };
    if (!steps.need("failed", "topic.visual", with_(said, none))) return steps.answer();
    return { end: "failed" };
  }
  if (!steps.need("write", "fs.write", { path: about.file, content: page })) return steps.answer();
  var made = { status: "made", slot: turn.slot };
  if (typeof turn.cost_usd === "number") made.cost = turn.cost_usd;
  if (!steps.need("made", "topic.visual", with_(said, made))) return steps.answer();
  return { end: "made" };
}

function with_(one, more) {
  var all = {};
  for (var key in one) all[key] = one[key];
  for (var other in more) all[other] = more[other];
  return all;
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
