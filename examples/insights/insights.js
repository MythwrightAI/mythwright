// insights: what happens around the factory, kept as tables of a project:
// a row for each build, for each install of a release, and for each move of
// the release branch (a merge train).
//
// Nothing writes these rows but this. Whatever did the work (a build
// wrapper, a CI job, a deploy script) only says what happened, with a key
// that can say that and nothing else, and a pipeline of the factory's own
// says it with an `emit` decision:
//
//   mw key insights --scope emit:build.ran --scope emit:release.installed --scope emit:train.landed
//   MW_TOKEN=<the key> mw emit build.ran --data '{"kind": "build", "built": "everything", "seconds": 201}'
//
// This, applied once to a project and left running, hears it and keeps the
// row: worded here (a title, how long it took as a person says it), its
// history said as the factory's own doing, under rules whoever runs the
// factory changes by loading another version. Its tables are kept with
// `by_hand: false`, so the client shows them to be read, sorted and
// gathered, never written in. What is said with a `project` in it is heard
// only by that project's.
//
//   mw blueprint load insights.js
//   mw apply insights --project shop
//
// Three topics, each a mapping of what happened (`mw emit <topic> --data`):
//
// - `build.ran`: a build ended. `kind` (one of `kinds`), `built` (what it
//   built), `seconds`, `result` (`passed` or `failed`), `date`
//   (`2026-11-30`), `began` (`3:04:05 PM CET`), `run`, `worktree`, `where`,
//   `whose`, `commit`, `branch`, `lane`, `card` (a card of the board),
//   `command`, `load`, `log`. A row of `builds` each time.
// - `release.installed`: a release was installed. `commit`, `before` (the
//   commit installed before it), `subject`, `commits` (the short ids between
//   the two), `result` (`up` or `failed`), `seconds`, `at` (when, as words),
//   `branch`, `address`, `environment`. A row of `deployments` each time, and
//   the train of that commit is marked installed.
// - `train.landed`: the release branch moved. `release` (the short id it
//   moved to: the row's key), `landed`, `first_commit` (when, as words),
//   `commits`, `cards`, `subjects`, `to_release_seconds`, `on_main` (`yes`
//   or `no`), `to_main_seconds`, `installed`. The train's row is added, or
//   changed where it is there: what a later word leaves out is kept, and
//   cards it names are added to those the row has.
//
// A field nobody said is left empty; a card that is not on the board is
// left out, so a row is never refused for it.

// What a row's history says of each change: written by this blueprint's
// steps, each line is said as the factory's own doing, by its bot, with the
// blueprint kept beside it, and not as whoever applied it.
var HISTORY = {
  "record.created": "{actor} added it",
  "record.updated": "{actor} {changes}",
  "record.removed": "{actor} took it away",
};

var meta = {
  name: "insights",
  description: "Keeps a project's tables of builds, deployments and merge trains from what scripts and pipelines say happened.",
  takes: [
    { name: "builds", kind: "text", default: "build-times", sentence: "The table a row is kept in for each build (`build.ran`)." },
    { name: "deployments", kind: "text", default: "deployments", sentence: "The table a row is kept in for each install of a release (`release.installed`)." },
    { name: "trains", kind: "text", default: "merge-trains", sentence: "The table a row is kept in for each move of the release branch (`train.landed`), one row a release commit." },
    { name: "board", kind: "text", default: "board", sentence: "The table whose records a build's `card` and a train's `cards` name." },
    {
      name: "kinds", kind: "list", default: ["build", "check", "lints", "client", "install", "package", "measured"],
      sentence: "What a build may be (`kind`): a word that is none of these is left out of its row.",
    },
    { name: "lanes", kind: "list", default: [], sentence: "The lanes a build may run in, where they are a choice: a lane that is none of them is left out. Nothing, for a lane of any words." },
    { name: "epoch", kind: "text", default: "", sentence: "A day (`2026-11-22`) a build's row counts the days since, as a number a chart can place over time. Nothing, for no such column." },
    { name: "days_field", kind: "text", default: "days", sentence: "The column the days since `epoch` are kept in." },
    {
      name: "numbers", kind: "list", default: ["seconds", "load", "commits", "to_release_hours", "to_main_hours", "days"],
      sentence: "The columns kept as numbers, so that they sort and chart as numbers; every other is words. A table made before with these as words keeps them so only where this names none of them.",
    },
  ],
  hears: [
    { name: "built", on: "build.ran", outside: true },
    { name: "installed", on: "release.installed", outside: true },
    { name: "landed", on: "train.landed", outside: true },
  ],
  // One word at a time: a train said twice at once is one row, and an
  // install finds the train it marks.
  one_at_a_time: true,
  does: ["collection.ensure", "record.add", "record.update", "rows.read", "board.list"],
  holds: ["records", "projects", "board"],
  ends: ["on"],
  cases: [
    {
      name: "the three tables are declared as it is applied, to be read and not written in by hand",
      view: { about: about({}), done: [] },
      answer: { do: [
        { key: "builds", must: true, do: "collection.ensure", with: tables(about({})).builds },
      ] },
    },
    {
      name: "a build is kept as a row, its title and how long it took worded here, its numbers as words where no column holds one",
      view: {
        about: about({ lanes: ["a", "b"], epoch: "2026-11-22", days_field: "days_since", numbers: [] }),
        by: "built",
        heard: { topic: "build.ran", data: {
          kind: "build", built: "cli", seconds: 201, result: "passed", date: "2026-11-23", began: "6:00:00 PM CET",
          worktree: "web713", where: "compare/target/work/web713", commit: "0123abcd", lane: "z", card: "shop-7", run: "r1",
        } },
        done: [{ key: "card", do: "board.list", status: "ended", output: { ids: ["shop-7"] } }],
      },
      answer: { do: [
        { key: "card", must: true, do: "board.list", with: { ids: ["shop-7"] } },
        { key: "row", must: true, do: "record.add", with: { collection: "build-times", fields: {
          title: "build cli · web713", run: "r1", date: "2026-11-23", began: "6:00:00 PM CET", kind: "build", built: "cli",
          seconds: "201", took: "3 min 21 s", days_since: "1.750", card: "shop-7", result: "passed",
          where: "compare/target/work/web713", commit: "0123abcd",
        } } },
      ] },
    },
    {
      name: "an install is kept as a row and marks its train installed",
      view: {
        about: about({}),
        by: "installed",
        heard: { topic: "release.installed", data: {
          commit: "abcdef0123", before: "99887766aa", subject: "Train 40", commits: ["abcdef0", "1234567"],
          result: "up", seconds: 70, at: "Dec 1, 6:17 PM CET", branch: "release",
        } },
        done: [
          { key: "row", do: "record.add", status: "ended", output: { id: "shop-deployments-3" } },
          { key: "train", do: "rows.read", status: "ended", output: { chosen: [{ id: "shop-merge-trains-9", release: "abcdef01" }] } },
        ],
      },
      answer: { do: [
        { key: "row", must: true, do: "record.add", with: { collection: "deployments", fields: {
          title: "Dec 1, 6:17 PM CET", result: "up", branch: "release", built: "built from abcdef01 of release: Train 40",
          why: "2 commits since 99887766: abcdef0 1234567", seconds: 70,
        } } },
        { key: "train", must: true, do: "rows.read", with: { collection: "merge-trains", saying: { release: "abcdef01" } } },
        { key: "marked", must: true, do: "record.update", with: { id: "shop-merge-trains-9", fields: { installed: "Dec 1, 6:17 PM CET" } } },
      ] },
    },
    {
      name: "a train already kept is changed, its cards added to and its hours worked out",
      view: {
        about: about({}),
        by: "landed",
        heard: { topic: "train.landed", data: {
          release: "abcdef01", landed: "Dec 1, 5:00 PM CET", cards: ["shop-2", "shop-9"], to_release_seconds: 5400,
          on_main: "yes", to_main_seconds: 90000,
        } },
        done: [
          { key: "train", do: "rows.read", status: "ended", output: { chosen: [{ id: "shop-merge-trains-9", release: "abcdef01", cards: ["shop-1"] }] } },
          { key: "installs", do: "rows.read", status: "ended", output: { rows: [{ id: "shop-deployments-3", title: "Dec 1, 6:17 PM CET", built: "built from abcdef01 of release: x" }] } },
          { key: "cards", do: "board.list", status: "ended", output: { ids: ["shop-2"] } },
        ],
      },
      answer: { do: [
        { key: "train", must: true, do: "rows.read", with: { collection: "merge-trains", saying: { release: "abcdef01" } } },
        { key: "installs", must: true, do: "rows.read", with: { collection: "deployments" } },
        { key: "cards", must: true, do: "board.list", with: { ids: ["shop-2", "shop-9"] } },
        { key: "row", must: true, do: "record.update", with: { id: "shop-merge-trains-9", fields: {
          release: "abcdef01", title: "Train landed Dec 1, 5:00 PM CET", landed: "Dec 1, 5:00 PM CET", cards: ["shop-1", "shop-2"],
          to_release: "1 h 30 min", to_release_hours: 1.5, on_main: "yes", to_main: "1 d 1 h", to_main_hours: 25,
          installed: "Dec 1, 6:17 PM CET",
        } } },
      ] },
    },
    {
      name: "a train not yet on main says so",
      view: {
        about: about({}),
        by: "landed",
        heard: { topic: "train.landed", data: { release: "abcdef01", commits: 3, on_main: "no" } },
        done: [
          { key: "train", do: "rows.read", status: "ended", output: { chosen: [] } },
          { key: "installs", do: "rows.read", status: "ended", output: { rows: [] } },
        ],
      },
      answer: { do: [
        { key: "train", must: true, do: "rows.read", with: { collection: "merge-trains", saying: { release: "abcdef01" } } },
        { key: "installs", must: true, do: "rows.read", with: { collection: "deployments" } },
        { key: "row", must: true, do: "record.add", with: { collection: "merge-trains", fields: {
          release: "abcdef01", title: "Train abcdef01", commits: 3, on_main: "no", to_main: "not yet on main",
        } } },
      ] },
    },
  ],
};

// The settings as they are when nothing is said, with `given` over them:
// for the cases.
function about(given) {
  var all = {
    builds: "build-times", deployments: "deployments", trains: "merge-trains", board: "board",
    kinds: ["build", "check", "lints", "client", "install", "package", "measured"], lanes: [], epoch: "", days_field: "days",
    numbers: ["seconds", "load", "commits", "to_release_hours", "to_main_hours", "days"],
  };
  for (var name in given) all[name] = given[name];
  return all;
}

function text() {
  return { type: "text" };
}

function choice(of) {
  return { type: "choice", of: of };
}

// The tables, as they are declared: what each column holds, in the order
// they are shown. A column of words that `numbers` names holds a number.
function tables(about) {
  var made = declared(about);
  [made.builds, made.deployments, made.trains].forEach(function (table) {
    for (var name in table.fields) {
      if (table.fields[name].type === "text" && name !== "title" && (about.numbers || []).indexOf(name) >= 0) table.fields[name] = { type: "number" };
    }
  });
  return made;
}

function declared(about) {
  var builds = {
    title: { type: "text", required: true },
    run: text(), date: { type: "date" }, began: text(), kind: choice(about.kinds), built: text(), seconds: text(), took: text(),
  };
  if (about.epoch) builds[about.days_field] = text();
  builds.card = { type: "record", of: about.board };
  builds.branch = text();
  builds.result = choice(["passed", "failed"]);
  builds.where = text();
  builds.whose = text();
  builds.commit = text();
  builds.lane = about.lanes.length ? choice(about.lanes) : text();
  builds.command = text();
  builds.load = text();
  builds.log = text();
  function table(name, title, description, fields) {
    return {
      name: name, title: title, description: description, fields: fields, by_hand: false,
      views: { all: { kind: "table" } }, history: HISTORY,
    };
  }
  return {
    builds: table(about.builds, "Build-times", "A row for each build, kept by the insights blueprint from what was said of it (build.ran).", builds),
    deployments: table(about.deployments, "Deployments", "A row for each install of a release, kept by the insights blueprint (release.installed).", {
      title: { type: "text", required: true },
      result: choice(["up", "failed"]), address: text(), branch: text(), built: text(), why: text(), environment: text(), seconds: text(),
    }),
    trains: table(about.trains, "Merge-trains", "A row for each move of the release branch, kept by the insights blueprint (train.landed).", {
      title: { type: "text", required: true },
      release: text(), landed: text(), first_commit: text(), commits: text(), cards: { type: "records", of: about.board },
      to_release: text(), to_release_hours: text(), on_main: choice(["yes", "no"]), to_main: text(), to_main_hours: text(),
      installed: text(), subjects: text(),
    }),
  };
}

var WAIT = {};

// What has been decided so far, a step at a time: each decided again in
// every answer, and the next only once the one before has ended. Every one
// must go well, or the run fails saying which.
function Steps(view) {
  var done = (this.done = {});
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
}
Steps.prototype.need = function (key, does, given) {
  this.decided.push({ key: key, must: true, do: does, with: given });
  var one = this.done[key];
  if (!one || one.status !== "ended") throw WAIT;
  return one.output || {};
};

function said(value) {
  return value !== undefined && value !== null && value !== "";
}

// A value as a column of words keeps it.
function words(value) {
  if (!said(value)) return "";
  return Array.isArray(value) ? value.join(" ") : String(value);
}

// The fields that say something, as they are written: a number where the
// column holds one, and one that does not read as a number left out.
function only(about, fields) {
  var kept = {};
  for (var name in fields) {
    var value = fields[name];
    if (!said(value) || (Array.isArray(value) && !value.length)) continue;
    if ((about.numbers || []).indexOf(name) >= 0 && typeof value === "string") {
      if (!isFinite(Number(value))) continue;
      value = Number(value);
    }
    kept[name] = value;
  }
  return kept;
}

function list(value) {
  if (!said(value)) return [];
  if (Array.isArray(value)) return value.map(String);
  return String(value).split(/[\s,]+/).filter(function (one) { return one; });
}

// How long a build took, as a person says it: 45 s, 3 min 21 s, 1 h 4 min.
function took(seconds) {
  var whole = Math.floor(Number(seconds));
  if (!isFinite(whole)) return "";
  if (whole < 60) return whole + " s";
  if (whole < 3600) {
    var rest = whole % 60;
    return Math.floor(whole / 60) + " min" + (rest ? " " + rest + " s" : "");
  }
  return Math.floor(whole / 3600) + " h " + Math.floor((whole % 3600) / 60) + " min";
}

// How long a train took, as a person says it: 42 min, 3 h 5 min, 2 d 4 h.
function waited(seconds) {
  var whole = Math.floor(Number(seconds));
  if (!isFinite(whole)) return "";
  if (whole < 3600) return Math.floor(whole / 60) + " min";
  if (whole < 86400) return Math.floor(whole / 3600) + " h " + Math.floor((whole % 3600) / 60) + " min";
  return Math.floor(whole / 86400) + " d " + Math.floor((whole % 86400) / 3600) + " h";
}

function hours(seconds) {
  var number = Number(seconds);
  return said(seconds) && isFinite(number) ? (number / 3600).toFixed(2) : "";
}

// The days from `epoch` to when a build began (`date` and `began`, the time
// of day as the machine said it), to three places: nothing where either
// cannot be read.
function days(epoch, date, began) {
  var day = /^(\d{4})-(\d{2})-(\d{2})$/;
  var from = day.exec(epoch || ""), on = day.exec(date || "");
  var clock = /^\s*(\d{1,2}):(\d{2})(?::(\d{2}))?\s*([AaPp][Mm])?/.exec(began || "");
  if (!from || !on || !clock) return "";
  var hour = Number(clock[1]) % (clock[4] ? 12 : 24) + (clock[4] && /p/i.test(clock[4]) ? 12 : 0);
  var at = Date.UTC(+on[1], +on[2] - 1, +on[3], hour, +clock[2], +(clock[3] || 0));
  return ((at - Date.UTC(+from[1], +from[2] - 1, +from[3])) / 86400000).toFixed(3);
}

// The cards of `ids` that are on the board: one that is not is left out.
function onBoard(s, key, ids) {
  if (!ids.length) return [];
  return s.need(key, "board.list", { ids: ids }).ids || [];
}

function built(s, about, data) {
  var cards = onBoard(s, "card", list(data.card));
  var kind = about.kinds.indexOf(data.kind) >= 0 ? data.kind : "";
  var where = words(data.where);
  var worktree = words(data.worktree) || where.split("/").filter(function (one) { return one; }).pop() || "here";
  var fields = {
    title: [kind || words(data.kind) || "build", words(data.built)].filter(said).join(" ") + " · " + worktree,
    run: words(data.run), date: words(data.date), began: words(data.began), kind: kind, built: words(data.built),
    seconds: words(data.seconds), took: said(data.seconds) ? took(data.seconds) : "",
  };
  if (about.epoch) fields[about.days_field] = days(about.epoch, data.date, data.began);
  fields.card = cards[0] || "";
  fields.branch = words(data.branch);
  fields.result = data.result === "passed" || data.result === "failed" ? data.result : "";
  fields.where = where;
  fields.whose = words(data.whose);
  fields.commit = words(data.commit);
  fields.lane = !about.lanes.length || about.lanes.indexOf(words(data.lane)) >= 0 ? words(data.lane) : "";
  fields.command = words(data.command).slice(0, 200);
  fields.load = words(data.load);
  fields.log = words(data.log);
  s.need("row", "record.add", { collection: about.builds, fields: only(about, fields) });
}

function installed(s, about, data) {
  var commit = words(data.commit), before = words(data.before);
  var commits = list(data.commits);
  var branch = words(data.branch) || "release";
  var title = words(data.at) || "Installed " + commit.slice(0, 8);
  var why = before ? commits.length + " commits since " + before.slice(0, 8) + ": " : "";
  s.need("row", "record.add", { collection: about.deployments, fields: only(about, {
    title: title,
    result: data.result === "up" || data.result === "failed" ? data.result : "",
    address: words(data.address),
    branch: branch,
    built: commit ? "built from " + commit.slice(0, 8) + " of " + branch + (said(data.subject) ? ": " + data.subject : "") : "",
    why: commits.length ? why + commits.join(" ") : commit,
    environment: words(data.environment),
    seconds: words(data.seconds),
  }) });
  // The train that brought it, where one is kept, is now installed.
  if (!commit) return;
  var train = s.need("train", "rows.read", { collection: about.trains, saying: { release: commit.slice(0, 8) } });
  (train.chosen || []).forEach(function (row, at) {
    s.need(at ? "marked-" + (at + 1) : "marked", "record.update", { id: row.id, fields: { installed: title } });
  });
}

function landed(s, about, data) {
  var release = words(data.release).slice(0, 8);
  if (!release) return;
  var had = (s.need("train", "rows.read", { collection: about.trains, saying: { release: release } }).chosen || [])[0];
  var installs = s.need("installs", "rows.read", { collection: about.deployments }).rows || [];
  var named = onBoard(s, "cards", list(data.cards));
  var cards = list(had && had.cards);
  named.forEach(function (card) { if (cards.indexOf(card) < 0) cards.push(card); });
  var install = installs.filter(function (row) { return words(row.built).indexOf("built from " + release + " ") === 0; }).pop();
  var onMain = data.on_main === true || data.on_main === "yes" ? "yes" : data.on_main === false || data.on_main === "no" ? "no" : "";
  var fields = only(about, {
    release: release,
    title: said(data.landed) ? "Train landed " + data.landed : had ? "" : "Train " + release,
    landed: words(data.landed),
    first_commit: words(data.first_commit),
    commits: words(data.commits),
    cards: cards,
    to_release: said(data.to_release_seconds) ? waited(data.to_release_seconds) : "",
    to_release_hours: hours(data.to_release_seconds),
    on_main: onMain,
    to_main: said(data.to_main_seconds) ? waited(data.to_main_seconds) : onMain === "no" ? "not yet on main" : "",
    to_main_hours: hours(data.to_main_seconds),
    installed: words(data.installed) || (install ? words(install.title) : ""),
    subjects: Array.isArray(data.subjects) ? data.subjects.join("\n") : words(data.subjects),
  });
  if (had) s.need("row", "record.update", { id: had.id, fields: fields });
  else s.need("row", "record.add", { collection: about.trains, fields: fields });
}

function next(view) {
  var s = new Steps(view);
  var about = view.about || {};
  var data = (view.heard && view.heard.data) || {};
  try {
    if (!view.heard) {
      var made = tables(about);
      s.need("builds", "collection.ensure", made.builds);
      s.need("deployments", "collection.ensure", made.deployments);
      s.need("trains", "collection.ensure", made.trains);
    } else if (view.by === "built") {
      built(s, about, data);
    } else if (view.by === "installed") {
      installed(s, about, data);
    } else if (view.by === "landed") {
      landed(s, about, data);
    }
    return { end: "on" };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
