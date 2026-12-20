// std/synced: a file kept in sync by itself (card 822), one a pipeline
// whose contract says `[sync] when` is `every <while>`, `at <time of day
// with its zone>` or `watch`. Kept going by `std/fills` for each such
// pipeline that is on (`synced-<row>`), stopped as it is paused or taken
// away, and started again as its contract changes.
//
//   every   a timer (`std/later`, begun again each time it is over, a
//           while the daemon was stopped in waited out from where it was):
//           a round as it is over
//   at      the time of day (`std/pipeline-at`, a time that came while the
//           daemon was stopped said once as it is back): a round then
//   watch   the file followed (`source.follow`, in memory: asked again as
//           the daemon starts, when a file changed while it was stopped
//           has one round); a round once a change has been quiet a while,
//           and one more after a round under way, however often it changed
//
// A file is followed from this instance's own first moment
// (`instance.active`), never in its first run: what is said before an
// instance is active is heard by nobody, and a change said between a
// follow begun there and that moment was lost (1 did so). As it is first
// followed, a round is asked for where the file is other than the last
// round read, so that a change before the following began is read too.
//
// Each round is asked for (`sync.begin`): begun as Sync now begins one, as
// whoever last set the pipeline, and never while one is under way. One
// begun late, the factory having been stopped, says so. Where none can be
// begun for want of somebody to begin it as, whoever set this going is
// told, in one line of the pipeline's.
//
// 3 is handed its pipeline by its name, as `std/fill` is, and the row of
// `fills` that holds it as `row` (card 901), so that its process is called
// by its pipeline's name. One begun under 2 was handed the row as its
// `pipeline` and no `row`, and goes on as it did: what it acts on is its
// row, which is `row` where it is said and `pipeline` where it is not.

var meta = {
  name: "std/synced",
  version: "3",
  labels: ["pipeline"],
  process_name: "${params.pipeline}",
  description: "Keeps a file in sync by itself: a round of it on a timer, at a time of day, or as the file changes, each begun as whoever set its pipeline.",
  takes: [
    { name: "project", label: "Project", kind: "text", says: "The project whose pipeline it is." },
    { name: "pipeline", label: "Pipeline", kind: "text", says: "The pipeline, by its name." },
    { name: "row", label: "Row", kind: "text", optional: true, says: "The row of the project's `fills` that holds the pipeline; where it is not said (begun under 2), `pipeline` is the row." },
    { name: "when", label: "When to sync", kind: "text", says: "When it is read again: `every 1h`, `at 02:00 Europe/Zagreb` or `watch`, as its contract says." },
  ],
  one_at_a_time: true,
  hears: [
    // Its own first moment: the file followed from then (a watch).
    { name: "first", on: "instance.active", scope: "own" },
    // What is followed is kept in memory: asked again as the daemon starts.
    { name: "started", on: "system.started" },
    // Its timer is over.
    { name: "waited", on: "instance.finished", scope: "own", where: { status: "done" } },
    // Its time of day came (`std/pipeline-at`).
    { name: "due", on: "pipeline.due", scope: "own" },
    // Its file changed, and has been quiet since (`source.follow`).
    { name: "changed", on: "project.connect.changed", where: { pipeline: "${params.row ?? params.pipeline}" } },
  ],
  does: ["sync.begin", "source.follow", "source.unfollow", "inbox.tell"],
  holds: ["records", "projects", "blueprints", "agents", "inbox"],
  ends: ["on"],
  stops: [{ do: "source.unfollow", with: { pipeline: "${params.row ?? params.pipeline}" } }],
  cases: [
    {
      name: "on a timer, it waits so long and follows nothing",
      view: { about: { project: "shop", pipeline: "Customers", row: "shop-fills-1", when: "every 1h" }, done: [] },
      answer: { do: [
        { key: "every", do: "start", with: { blueprint: "std/later", as: "every", with: { after: "1h", about: "shop-fills-1" } } },
        { key: "at", do: "stop", with: { instance: "at", missing_ok: true } },
        { key: "follow", do: "source.unfollow", with: { pipeline: "shop-fills-1" } },
      ] },
    },
    {
      name: "at a time of day, it hears that time and waits for nothing else",
      view: { about: { project: "shop", pipeline: "Customers", row: "shop-fills-1", when: "at 02:00 Europe/Zagreb" }, done: [] },
      answer: { do: [
        { key: "every", do: "stop", with: { instance: "every", missing_ok: true } },
        { key: "at", do: "start", with: { blueprint: "std/pipeline-at", as: "at", with: { project: "shop", row: "shop-fills-1", at: "02:00 Europe/Zagreb" } } },
        { key: "follow", do: "source.unfollow", with: { pipeline: "shop-fills-1" } },
      ] },
    },
    {
      name: "as the file changes, it waits for nothing else, and follows the file only once it is itself listening",
      view: { about: { project: "shop", pipeline: "Customers", row: "shop-fills-1", when: "watch" }, done: [] },
      answer: { do: [
        { key: "every", do: "stop", with: { instance: "every", missing_ok: true } },
        { key: "at", do: "stop", with: { instance: "at", missing_ok: true } },
      ] },
    },
    {
      name: "at its own first moment, the file is followed, and a round asked for where it is other than the last round read",
      view: {
        instance: { id: "in_s1" },
        about: { project: "shop", pipeline: "Customers", row: "shop-fills-1", when: "watch" },
        heard: { topic: "instance.active", source: { instance: "in_s1" }, data: {} },
        done: [{ key: "follow", do: "source.follow", status: "ended", output: { path: "data/c.csv", told: true } }],
      },
      answer: { do: [
        { key: "follow", do: "source.follow", with: { pipeline: "shop-fills-1" } },
        { key: "begin", do: "sync.begin", with: { pipeline: "shop-fills-1", why: "watch", first: true } },
      ] },
    },
    {
      name: "the first moment of its timer is not its own, and does nothing",
      view: {
        instance: { id: "in_s1" },
        about: { project: "shop", pipeline: "Customers", row: "shop-fills-1", when: "every 1h" },
        heard: { topic: "instance.active", source: { instance: "in_t1" }, data: {} },
        done: [],
      },
      answer: { end: "on" },
    },
    {
      name: "at its own first moment on a timer, it follows nothing",
      view: {
        instance: { id: "in_s1" },
        about: { project: "shop", pipeline: "Customers", row: "shop-fills-1", when: "every 1h" },
        heard: { topic: "instance.active", source: { instance: "in_s1" }, data: {} },
        done: [],
      },
      answer: { end: "on" },
    },
    {
      name: "its timer over, a round is asked for and the timer begun again",
      view: {
        about: { project: "shop", pipeline: "Customers", row: "shop-fills-1", when: "every 1h" },
        heard: { topic: "instance.finished", source: { instance: "in_t1" }, data: { key: "every", status: "done" } },
        done: [{ key: "begin", do: "sync.begin", status: "ended", output: { begun: true, instance: "in_r1", late: "" } }],
      },
      answer: { do: [
        { key: "begin", do: "sync.begin", with: { pipeline: "shop-fills-1", why: "every", later: "in_t1" } },
        { key: "again", do: "start", with: { blueprint: "std/later", as: "every", with: { after: "1h", about: "shop-fills-1" } } },
      ] },
    },
    {
      name: "its time of day come, a round is asked for, said when it was due",
      view: {
        about: { project: "shop", pipeline: "Customers", row: "shop-fills-1", when: "at 02:00 UTC" },
        heard: { topic: "pipeline.due", data: { project: "shop", row: "shop-fills-1", at: 1767232800000 } },
        done: [],
      },
      answer: { do: [{ key: "begin", do: "sync.begin", with: { pipeline: "shop-fills-1", why: "at", due: 1767232800000 } }] },
    },
    {
      name: "its file changed, a round is asked for, said when it changed",
      view: {
        about: { project: "shop", pipeline: "Customers", row: "shop-fills-1", when: "watch" },
        heard: { topic: "project.connect.changed", ts: 1767225602000, data: { project: "shop", pipeline: "shop-fills-1" } },
        done: [],
      },
      answer: { do: [{ key: "begin", do: "sync.begin", with: { pipeline: "shop-fills-1", why: "watch", since: 1767225602000 } }] },
    },
    {
      name: "as the daemon starts, a file followed is followed again, and a round asked for where it changed meanwhile",
      view: {
        about: { project: "shop", pipeline: "Customers", row: "shop-fills-1", when: "watch" },
        heard: { topic: "system.started", data: {} },
        done: [{ key: "follow", do: "source.follow", status: "ended", output: { path: "data/c.csv", told: true } }],
      },
      answer: { do: [
        { key: "follow", do: "source.follow", with: { pipeline: "shop-fills-1" } },
        { key: "begin", do: "sync.begin", with: { pipeline: "shop-fills-1", why: "watch", check: true } },
      ] },
    },
    {
      name: "as the daemon starts, a timer and a time of day go on by themselves",
      view: { about: { project: "shop", pipeline: "Customers", row: "shop-fills-1", when: "every 1h" }, heard: { topic: "system.started", data: {} }, done: [] },
      answer: { end: "on" },
    },
    {
      name: "one begun under 2, handed its row as its pipeline, acts on that row as it did",
      view: { about: { project: "shop", pipeline: "shop-fills-1", when: "at 02:00 Europe/Zagreb" }, done: [] },
      answer: { do: [
        { key: "every", do: "stop", with: { instance: "every", missing_ok: true } },
        { key: "at", do: "start", with: { blueprint: "std/pipeline-at", as: "at", with: { project: "shop", row: "shop-fills-1", at: "02:00 Europe/Zagreb" } } },
        { key: "follow", do: "source.unfollow", with: { pipeline: "shop-fills-1" } },
      ] },
    },
    {
      name: "one begun under 2 asks for its round of that row",
      view: {
        about: { project: "shop", pipeline: "shop-fills-1", when: "watch" },
        heard: { topic: "project.connect.changed", ts: 1767225602000, data: { project: "shop", pipeline: "shop-fills-1" } },
        done: [],
      },
      answer: { do: [{ key: "begin", do: "sync.begin", with: { pipeline: "shop-fills-1", why: "watch", since: 1767225602000 } }] },
    },
    {
      name: "where no round can be begun for want of somebody to begin it as, whoever set this going is told",
      view: {
        about: { project: "shop", pipeline: "Customers", row: "shop-fills-1", when: "at 02:00 UTC" },
        heard: { topic: "pipeline.due", data: { project: "shop", row: "shop-fills-1", at: 1767232800000 } },
        done: [{ key: "begin", do: "sync.begin", status: "failed", why: "a round of Customers is begun as whoever last set it, user:u2, who is no person here now" }],
      },
      answer: { do: [
        { key: "begin", do: "sync.begin", with: { pipeline: "shop-fills-1", why: "at", due: 1767232800000 } },
        { key: "unbegun", do: "inbox.tell", with: {
          to: "applier", why: "connected", about: "shop-fills-1",
          says: "A round of a file kept in sync by itself was not begun: a round of Customers is begun as whoever last set it, user:u2, who is no person here now",
        } },
      ] },
    },
  ],
};

// What has been decided so far: what each gave once it has ended, or why it failed (`tried`).
function Steps(view) {
  this.done = {};
  var done = this.done;
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
  this.waiting = false;
}
Steps.prototype.tried = function (key, does, given) {
  this.decided.push({ key: key, do: does, with: given });
  var done = this.done[key];
  if (!done || done.status === "in hand") {
    this.waiting = true;
    return null;
  }
  if (done.status === "ended") return done.output || {};
  return { failed: done.why || "it failed" };
};
Steps.prototype.answer = function () {
  return this.waiting ? { do: this.decided } : { end: "on" };
};

// When it syncs: the word, and what comes after it.
function when(about) {
  var said = String(about.when || "").trim();
  var at = said.indexOf(" ");
  return at < 0 ? { word: said, rest: "" } : { word: said.slice(0, at), rest: said.slice(at + 1).trim() };
}

// The row of `fills` that holds its pipeline: `row`, or, begun under 2, `pipeline`.
function rowOf(about) {
  return about.row || about.pipeline;
}

function timer(about) {
  return { blueprint: "std/later", as: "every", with: { after: when(about).rest, about: rowOf(about) } };
}

// What waits for its rounds, made as `when` says; what waited otherwise stopped.
function setUp(s, about) {
  var said = when(about);
  if (said.word === "every") s.tried("every", "start", timer(about));
  else s.tried("every", "stop", { instance: "every", missing_ok: true });
  if (said.word === "at") s.tried("at", "start", { blueprint: "std/pipeline-at", as: "at", with: { project: about.project, row: rowOf(about), at: said.rest } });
  else s.tried("at", "stop", { instance: "at", missing_ok: true });
  // A file to follow is followed once this is listening (`first`); one followed before is let go.
  if (said.word !== "watch") s.tried("follow", "source.unfollow", { pipeline: rowOf(about) });
  return s.answer();
}

// A round asked for; where none could be begun for want of whom to begin it as, whoever set this going told.
function begin(s, about, given) {
  var asked = { pipeline: rowOf(about) };
  for (var key in given) asked[key] = given[key];
  var began = s.tried("begin", "sync.begin", asked);
  if (began && began.failed) {
    s.tried("unbegun", "inbox.tell", {
      to: "applier", why: "connected", about: rowOf(about),
      says: "A round of a file kept in sync by itself was not begun: " + began.failed,
    });
  }
  return began;
}

function next(view) {
  var about = view.about || {};
  var heard = view.heard;
  var s = new Steps(view);
  if (!heard) return setUp(s, about);
  var data = heard.data || {};
  switch (heard.topic) {
    case "instance.active":
      // Its own, and not that of a timer it started.
      if ((heard.source || {}).instance !== (view.instance || {}).id || when(about).word !== "watch") return s.answer();
      if (!s.tried("follow", "source.follow", { pipeline: rowOf(about) })) return s.answer();
      begin(s, about, { why: "watch", first: true });
      return s.answer();
    case "system.started":
      if (when(about).word !== "watch") return s.answer();
      if (!s.tried("follow", "source.follow", { pipeline: rowOf(about) })) return s.answer();
      begin(s, about, { why: "watch", check: true });
      return s.answer();
    case "instance.finished":
      if (data.key !== "every" || when(about).word !== "every") return s.answer();
      begin(s, about, { why: "every", later: (heard.source || {}).instance || "" });
      s.tried("again", "start", timer(about));
      return s.answer();
    case "pipeline.due":
      begin(s, about, { why: "at", due: data.at });
      return s.answer();
    case "project.connect.changed":
      begin(s, about, { why: "watch", since: heard.ts || 0 });
      return s.answer();
    default:
      return s.answer();
  }
}
