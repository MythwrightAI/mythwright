// std/simulate: a simulation made as a guided process (card 1424, spec
// @-topics-1377), which takes over the simulations `std/visualise` made in one
// turn: a page asked for a simulation of a section's ideas is made by this.
//
// Its stages are steps of `std/guided`, rows of a table of the project a
// person edits (`<name>-steps`), given where it has none: the brief (its
// sections checked), the model (checked headless against the simulation
// contract, `sim.check`) and the view (one page of HTML that plays it). Each
// is worked by its agent, checked, and gated as the project's mode says.
//
// Then it runs: the model swept headless over its seeds and the parameters it
// is asked to sweep (`sim.sweep`), one row a run in a table of the project
// (`<name>-runs`), with its measures at its last step. A person reviews it
// under `guided`: approved, or changes asked, which go back to the model with
// their words and are run again. Last, publishing is one action, not a
// blueprint: the page that asked is told its simulation is made, a page of the
// findings is made under it, and that page is made a web page only where it
// was asked to be public, which asks a person whatever the mode.
//
//   mw apply std/simulate --project night --param title='Black Friday at midnight' \
//       --param brief='Four strategies for a sale at midnight' --param sweep='{"strategy":[1,2,3,4]}'

var meta = {
  name: "std/simulate",
  version: 2,
  description: "A simulation made as a guided process: its brief, its model checked headless against the contract and its view, then swept over seeds and parameters into a table, reviewed and published.",
  takes: [
    { name: "project", label: "Project", kind: "text", says: "The project it is made in." },
    { name: "title", label: "Title", kind: "text", says: "What it is called." },
    { name: "name", label: "Name", kind: "text", default: "", says: "Its name as a word, which its tables and files are called by; made from its title where none is said." },
    { name: "brief", label: "Brief", kind: "text", default: "", says: "What is to be simulated, in a few words, for its brief." },
    { name: "topic", label: "Topic", kind: "text", default: "", says: "The page that asked for it, by its id, where a page did: told as it is made, and its findings made under it." },
    { name: "visual", label: "Visual", kind: "text", default: "", says: "Which of that page's visuals it is (`v1`)." },
    { name: "file", label: "File", kind: "text", default: "", says: "Its view's file, from the top of the project; `sim/<name>/index.html` where none is said." },
    { name: "passage", label: "Passage", kind: "text", default: "", says: "The words of the page it is of." },
    { name: "heading", label: "Heading", kind: "text", default: "", says: "The heading of the section it is of." },
    { name: "around", label: "Surrounding text", kind: "text", default: "", says: "What is around them on the page." },
    { name: "asked", label: "Question", kind: "text", default: "", says: "What whoever asked for it wants to see; made again, the changes asked for." },
    { name: "again", label: "Make again", kind: "flag", default: false, says: "Whether it is made again, from what was made before: its model is worked again with what was asked." },
    { name: "asked_at", label: "Asked at", kind: "number", default: 0, says: "When the page asked for it, as the page knows the asking." },
    { name: "agent", label: "Agent", kind: "text", default: "", says: "The agent that works its steps: by its name, or `role:<role>`; the project's tutor where none is named." },
    { name: "channel", label: "Channel", kind: "text", default: "", says: "Where its gates are asked; the project's own channel where none is named." },
    { name: "mode", label: "Gate mode", choices: ["", "guided", "autopilot"], kind: "text", default: "", says: "How its steps are gated: `guided` or `autopilot`; the project's mode where none is said. It asks more people than the project's mode and never fewer: under the project's `guided` a person presses, whatever it says." },
    { name: "seeds", label: "Seeds", kind: "list", default: [1, 2, 3], says: "The seeds each set of parameters is run from." },
    { name: "sweep", label: "Sweep", kind: "table", default: {}, says: "Each parameter swept, with the list of values it takes; none, its defaults alone." },
    { name: "steps", label: "Steps", kind: "number", default: 200, says: "How many steps each run of the sweep takes." },
    { name: "most", label: "Maximum runs", kind: "number", default: 1000, says: "The most runs a sweep makes." },
    { name: "fuel", label: "Fuel", kind: "number", default: 0, says: "How much one call of the model may spend in its sweep, and in its check at its step; the engine's usual where none is said. A model that plays much of its world in a step needs more." },
    { name: "public", label: "Public", kind: "flag", default: false, says: "Whether its findings are published as a web page: asked of a person whatever the mode." },
    { name: "within", label: "Time limit", kind: "text", default: "", says: "How long one turn of a step may take, as `30m`." },
  ],
  does: ["text.put", "fs.read", "rows.read", "sim.sweep", "collection.ensure", "record.add", "channel.post", "topic.visual", "page.make", "record.update"],
  holds: ["records", "projects", "blueprints", "channels"],
  ends: ["made", "stopped", "failed"],
  cases: [
    {
      name: "the words of each step are put together first",
      view: { about: about({}), instance: { id: "in_m1" }, done: [] },
      answer: { do: words() },
    },
    {
      name: "its steps are a guided process over its own table, given its three where it has none",
      view: { about: about({}), instance: { id: "in_m1" }, done: worded() },
      answer: { do: words().concat([guidedOf(0, "")]) },
    },
    {
      name: "a guided process stopped stops the simulation, and the page is told",
      view: { about: about({}), instance: { id: "in_m1" }, done: worded().concat([ended("guided-0", "call", { stopped: "r2" })]) },
      answer: { do: words().concat([guidedOf(0, ""), {
        key: "told", must: true, do: "topic.visual", with: { topic: "@-topics-3", visual: "v1", asked_at: 5, status: "failed", why: "It was stopped at one of its steps." },
      }]) },
    },
  ],
};

// What a case is shown: a page's simulation in a project called night.
function about(more) {
  var given = {
    project: "night", title: "Black Friday", name: "", brief: "", topic: "@-topics-3", visual: "v1", file: "visuals/black-friday-v1.html",
    passage: "Four strategies.", heading: "The night", around: "", asked: "", again: false, asked_at: 5, agent: "", channel: "",
    mode: "", seeds: [1, 2, 3], sweep: {}, steps: 200, most: 1000, fuel: 0, public: false, within: "",
  };
  for (var key in more) given[key] = more[key];
  return given;
}
function ended(key, does, output) {
  return { key: key, do: does, status: "ended", output: output };
}
function words() {
  return [
    { key: "brief-words", must: true, do: "text.put", with: { parts: [{ from: "simulate/brief.md", with: {
      title: "Black Friday", file: "visuals/black-friday-v1.brief.md", about: "The section it is of: The night\n\nFour strategies.",
    } }] } },
    { key: "model-words", must: true, do: "text.put", with: { parts: [{ from: "simulate/model.md", with: {
      title: "Black Friday", file: "visuals/black-friday-v1.model.js", brief: "visuals/black-friday-v1.brief.md",
    } }] } },
    { key: "view-words", must: true, do: "text.put", with: { parts: [{ from: "simulate/view.md", with: {
      title: "Black Friday", file: "visuals/black-friday-v1.html", model: "visuals/black-friday-v1.model.js",
    } }] } },
  ];
}
function worded() {
  return [ended("brief-words", "text.put", { text: "B" }), ended("model-words", "text.put", { text: "M" }), ended("view-words", "text.put", { text: "V" })];
}
function guidedOf(n, changes) {
  return { key: "guided-" + n, must: true, do: "call", with: { blueprint: "std/guided", as: "guided-" + n, with: {
    project: "night", title: "Black Friday", table: "black-friday-v1-steps", channel: "", agent: "role:tutor", mode: "",
    within: "", from: "", changes: changes, defaults: [
      { title: "Brief", order: 1, learn: "B", file: "visuals/black-friday-v1.brief.md", checks: ["file", "sections"], sections: ["What it simulates", "Parameters", "Measures"] },
      { title: "Model", order: 2, learn: "M", file: "visuals/black-friday-v1.model.js", checks: ["file", "sim"] },
      { title: "View", order: 3, learn: "V", file: "visuals/black-friday-v1.html", checks: ["file"] },
    ],
  } } };
}

var WAIT = {};

// The project's mode, as its rows say it where it has any (`run-mode`); `autopilot` where it has none. Guided where any
// of them says so: a row added beside the project's never has fewer people asked (decision 0047).
function modeOf(read) {
  var rows = read && !read.failed ? read.rows || [] : [];
  if (rows.some(function (row) { return row.mode === "guided"; })) return "guided";
  var mode = rows.length ? rows[0].mode : "";
  return ["autopilot", "agent", "direct"].indexOf(mode) >= 0 ? mode : "autopilot";
}

// The mode a gate is pressed under: what the process was handed (`own`), which asks more people than its project's does
// and never fewer (decision 0047). `read` gives the project's, and is asked only where what was handed leaves it open.
function modeUnder(own, read) {
  if (own === "guided") return own;
  var mode = modeOf(read());
  return mode === "guided" ? mode : own || mode;
}

function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
}
Steps.prototype.need = function (key, does, given, each) {
  var one = { key: key, must: true, do: does, with: given };
  if (each) one.each = each;
  this.decided.push(one);
  var done = this.done[key];
  if (!done || done.status !== "ended") throw WAIT;
  return done.output || {};
};
// Several decided together: what each gave, once every one has ended.
Steps.prototype.all = function (list) {
  var self = this;
  list.forEach(function (one) { self.decided.push({ key: one[0], must: true, do: one[1], with: one[2] }); });
  return list.map(function (one) {
    var done = self.done[one[0]];
    if (!done || done.status !== "ended") throw WAIT;
    return done.output || {};
  });
};
Steps.prototype.tried = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given });
  var done = this.done[key];
  if (!done || done.status === "in hand") throw WAIT;
  if (done.status === "ended") return done.output || {};
  return { failed: done.why || "it failed" };
};
Steps.prototype.both = function (first, second) {
  this.decided.push(first, second);
  var a = this.done[first.key], b = this.done[second.key];
  if (!a || a.status !== "ended" || !b || b.status !== "ended") throw WAIT;
  return a.output || {};
};

// Its name as a word: what it was called, or its title, in lowercase words joined by `-`.
function nameOf(about) {
  var said = about.name || (about.topic && about.visual ? about.title + " " + about.visual : about.title) || "simulation";
  return said.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "").slice(0, 48) || "simulation";
}

// Where its brief and model are: beside its view's file, or in a folder of its own.
function files(about, name) {
  var view = about.file || "sim/" + name + "/index.html";
  var stem = view.replace(/(\/index)?\.html?$/, "");
  return { view: view, brief: stem + (/\/index\.html?$/.test(view) ? "/brief.md" : ".brief.md"), model: stem + (/\/index\.html?$/.test(view) ? "/model.js" : ".model.js") };
}

// What the brief is to be of: what was asked, or the page's words.
function asking(about) {
  var parts = [];
  if (about.brief) parts.push(about.brief);
  if (about.heading) parts.push("The section it is of: " + about.heading);
  if (about.passage) parts.push(about.passage);
  if (about.around) parts.push("What is around it on the page:\n\n" + about.around);
  if (about.asked && !about.again) parts.push("Whoever asked for it wants to see: " + about.asked);
  return parts.join("\n\n");
}

// A number as a table cell says it: at most three places after the point.
function shown(value) {
  return typeof value === "number" ? String(Math.round(value * 1000) / 1000) : String(value);
}

// What its sweep found: each set of parameters, with each measure's mean over its seeds.
function findings(rows, measures, title) {
  var sets = [], by = {};
  rows.forEach(function (row) {
    var key = JSON.stringify(row.params || {});
    if (!by[key]) { by[key] = { params: row.params || {}, runs: [] }; sets.push(key); }
    by[key].runs.push(row.measures || {});
  });
  var swept = [];
  sets.forEach(function (key) {
    for (var name in by[key].params) if (swept.indexOf(name) < 0 && sets.length > 1) swept.push(name);
  });
  swept = swept.filter(function (name) {
    return sets.some(function (key) { return JSON.stringify(by[key].params[name]) !== JSON.stringify(by[sets[0]].params[name]); });
  });
  var head = swept.concat(measures.map(function (one) { return one.name + (one.unit ? " (" + one.unit + ")" : ""); }));
  var lines = ["# " + title + ": findings", "", "Each row is the mean over its seeds of each measure at the last step.", "",
    "| " + (head.length ? head.join(" | ") : "runs") + " |", "|" + head.map(function () { return "---"; }).join("|") + "|"];
  sets.forEach(function (key) {
    var cells = swept.map(function (name) { return shown(by[key].params[name]); });
    measures.forEach(function (one) {
      var runs = by[key].runs, sum = 0;
      runs.forEach(function (measured) { sum += Number(measured[one.name]) || 0; });
      cells.push(shown(runs.length ? sum / runs.length : 0));
    });
    lines.push("| " + cells.join(" | ") + " |");
  });
  return lines.join("\n");
}

// A question only a person answers, by pressing one of its choices (decision 0047): a `decide` block of a message of the
// run's own. The press is listened for before it is asked for; what is heard is held to that message, so a block of the
// same name in another message answers nothing; and it is held to a person, whatever the message says of who may.
// Words with no choice answer nothing either: they are handed back as they are said (`said`), or passed over (`pressed`),
// and the question stands. The same in `std/guided-step`, `std/milestone` and `std/simulate`, held so by a test.
function Gate(s, nth, name, channel, body, choices) {
  this.s = s;
  this.nth = nth;
  this.choices = choices;
  this.channel = channel;
  this.heard = 0;
  this.where = "event.data.block == '" + name + "' && starts_with(event.data.by ?? '', 'user:')";
  this.wait = { key: "wait-" + nth, must: true, do: "wait", with: { event: "channel.decided", where: this.where } };
  this.post = { key: "gate-" + nth, must: true, do: "channel.post", with: {
    channel: channel, body: body + "\n\n```decide\n" + choices.join(" | ") + "\nname: " + name + "\nwho: people\n```",
  } };
}
// What a person says of it next: `choice`, one of those it offers, with their `comment`; or `comment` alone.
Gate.prototype.said = function () {
  for (;;) {
    var out;
    if (!this.heard) {
      out = this.s.both(this.wait, this.post);
      this.id = (this.s.done[this.post.key].output || {}).id || "";
    } else {
      var next = { event: "channel.decided", where: this.where + " && event.data.id == '" + this.id + "'" };
      if (this.place) next.after = this.place;
      out = this.s.need("wait-" + this.nth + "-" + (this.heard + 1), "wait", next);
    }
    this.heard++;
    this.place = out.place;
    var data = (out.event || {}).data || {};
    if (!this.id || data.id !== this.id || String(data.by || "").indexOf("user:") !== 0) continue;
    if (data.choice && this.choices.indexOf(data.choice) < 0) continue;
    if (data.choice || data.comment) return { choice: data.choice || "", comment: data.comment || "", who: data.by_name || "Somebody" };
  }
};
// Says once, under it, that words alone leave it as it was.
Gate.prototype.stands = function () {
  if (this.told) return;
  this.told = true;
  this.s.tried("stands-" + this.nth, "channel.post", {
    channel: this.channel, thread: this.id, body: "This still waits: words alone choose nothing. Choose one of: " + this.choices.join(", ") + ".",
  });
};
// The choice a person presses, whatever is written before it.
Gate.prototype.pressed = function () {
  for (;;) {
    var said = this.said();
    if (said.choice) return said;
    this.stands();
  }
};

// A gate of this one, in the channel its gates are asked in.
function gate(s, about, me, nth, body, choices) {
  return new Gate(s, nth, "s-" + me + "-" + nth, about.channel || about.project, body, choices).pressed();
}

function told(s, about, status, why) {
  if (!about.topic) return;
  var said = { topic: about.topic, visual: about.visual, asked_at: about.asked_at, status: status };
  if (why) said.why = why;
  s.need("told", "topic.visual", said);
}

function next(view) {
  var s = new Steps(view);
  var about = view.about || {};
  var me = (view.instance || {}).id || "sim";
  var name = nameOf(about);
  var at = files(about, name);
  var title = about.title || "The simulation";
  try {
    // The words of its three steps, put together at once.
    var worded = s.all([
      ["brief-words", "text.put", { parts: [{ from: "simulate/brief.md", with: { title: title, file: at.brief, about: asking(about) } }] }],
      ["model-words", "text.put", { parts: [{ from: "simulate/model.md", with: { title: title, file: at.model, brief: at.brief } }] }],
      ["view-words", "text.put", { parts: [{ from: "simulate/view.md", with: { title: title, file: at.view, model: at.model } }] }],
    ]);
    var brief = worded[0], model = worded[1], shows = worded[2];
    var defaults = [
      { title: "Brief", order: 1, learn: brief.text, file: at.brief, checks: ["file", "sections"], sections: ["What it simulates", "Parameters", "Measures"] },
      { title: "Model", order: 2, learn: model.text, file: at.model, checks: ["file", "sim"] },
      { title: "View", order: 3, learn: shows.text, file: at.view, checks: ["file"] },
    ];
    var from = "", changes = about.again ? about.asked : "";
    for (var n = 0; n < 16; n++) {
      var process = {
        project: about.project, title: title, table: name + "-steps", channel: about.channel, agent: about.agent || "role:tutor",
        mode: about.mode, within: about.within, from: from, changes: changes, defaults: defaults,
      };
      // Its model's check at its step may spend what its sweep may (card 1489).
      if (about.fuel > 0) process.fuel = about.fuel;
      var guided = s.need("guided-" + n, "call", { blueprint: "std/guided", as: "guided-" + n, with: process });
      if (guided.stopped) {
        told(s, about, "failed", "It was stopped at one of its steps.");
        return { end: "stopped", said: { stopped: guided.stopped } };
      }
      var source = s.need("model-" + n, "fs.read", { path: at.model, missing_ok: true });
      var asked = { source: source.content || "", seeds: about.seeds, sweep: about.sweep || {}, steps: about.steps, most: about.most };
      if (about.fuel > 0) asked.fuel = about.fuel;
      var swept = s.tried("sweep-" + n, "sim.sweep", asked);
      if (swept.failed) {
        // Said where its gates are asked, so whoever watches it knows, and on the page that asked.
        s.need("failed-" + n, "channel.post", { channel: about.channel || about.project,
          body: "**" + title + "**: its sweep did not run, and it ends here: " + swept.failed + ". Change its model or its sweep (`fuel`, `steps`, `sweep`), and start it again." });
        told(s, about, "failed", "Its sweep did not run: " + swept.failed);
        return { end: "failed", said: { why: swept.failed } };
      }
      var measures = (swept.meta || {}).measures || [];
      var fields = { title: { type: "text", required: true }, seed: { type: "number" }, params: { type: "text" }, sweep: { type: "number" } };
      measures.forEach(function (one) { if (!fields[one.name]) fields[one.name] = { type: "number" }; });
      var views = {};
      views[name + "-runs"] = { kind: "table" };
      s.need("table-" + n, "collection.ensure", { name: name + "-runs", project: about.project, fields: fields, views: views });
      var rows = (swept.rows || []).map(function (row) {
        var cells = { title: "seed " + row.seed + Object.keys(row.params || {}).map(function (key) { return ", " + key + " " + JSON.stringify(row.params[key]); }).join(""),
          seed: row.seed, params: JSON.stringify(row.params || {}), sweep: n + 1 };
        measures.forEach(function (one) { cells[one.name] = Number((row.measures || {})[one.name]); });
        return { project: about.project, collection: name + "-runs", fields: cells };
      });
      if (rows.length) s.need("rows-" + n, "record.add", {}, rows);
      var found = findings(swept.rows || [], measures, title);
      // Reviewed by a person under `guided`: approved, or changes that go back to the model with their words.
      var mode = modeUnder(about.mode, function () { return s.tried("mode-" + n, "rows.read", { project: about.project, collection: "run-mode" }); });
      if (mode !== "guided") break;
      var press = gate(s, about, me, n + 1, "**" + title + "** ran " + (swept.rows || []).length + " times, a row each in `" + name + "-runs`.\n\n" + found +
        "\n\nApprove it, or choose Changes asked and say what to change of its model.", ["Approve", "Changes asked", "Stop"]);
      if (press.choice === "Stop") {
        told(s, about, "failed", "It was stopped at its review.");
        return { end: "stopped", said: { stopped: "review" } };
      }
      if (press.choice === "Approve") break;
      from = (guided.approved || [])[1] || "";
      changes = press.comment || "Change the model.";
    }
    // Published: the page that asked told it is made, and its findings a page of their own.
    told(s, about, "made");
    var place = about.topic ? { under: about.topic } : { project: about.project };
    var page = s.need("findings", "page.make", with_({ title: title + ": findings", body: found }, place));
    var published = false;
    if (about.public) {
      // Publishing asks a person whatever the mode.
      var asked = gate(s, about, me, 100, "**" + title + "**'s findings are ready to publish as a web page: " + page.id + ".", ["Publish", "Keep it unpublished"]);
      if (asked.choice === "Publish") {
        s.need("published", "record.update", { id: page.id, fields: { page_web: true } });
        published = true;
      }
    }
    return { end: "made", said: { table: name + "-runs", runs: (swept.rows || []).length, findings: page.id, published: published } };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}

function with_(one, more) {
  var all = {};
  for (var key in one) all[key] = one[key];
  for (var other in more) all[other] = more[other];
  return all;
}
