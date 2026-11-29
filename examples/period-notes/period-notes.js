// Notes by the period they are of: years, quarters, months, weeks and days.
//
// Each is a library of its own: a folder of Markdown files under `notes/`,
// written in an editor, by an agent or in the client. Each names the period
// it is in (a quarter its year, a month its quarter, a week its month, a
// day its week), in the settings at the head of its file. Nothing else
// says how they fit together: in the client's table of years, a year is
// opened into the quarters that name it, a quarter into its months, and so
// on down to the days.
//
// The days are kept private: read by whoever holds `private:journal`, which
// is the owner, and whoever the owner gives it to (a key made with
// `--scope private:journal`, an agent whose row holds it). An agent working
// in the project that was not given it is not shown them: not as records,
// not as files, not found by searching, and not behind its wall. Say
// another word with `private`, or nothing to keep them from nobody.
//
//   mw blueprint load examples/period-notes/period-notes.js
//   mw apply period-notes --project life
//   mw record add life years title=2026 path=2026
//   mw record add life quarters "title=2026 Q4" path=2026-q4 year=life-years:2026
//   mw record add life months "title=November 2026" path=2026-11 quarter=life-quarters:2026-q4
//   mw record add life weeks "title=Week 46" path=2026-w46 month=life-months:2026-11
//   mw record add life days title=Saturday path=2026-11-14 day=2026-11-14 week=life-weeks:2026-w46

var meta = {
  name: "period-notes",
  takes: [
    {
      name: "folder", kind: "text", default: "notes",
      sentence: "The folder of the project the notes are in, a folder a period under it: `notes/years`, `notes/days`.",
    },
    {
      name: "private", kind: "text", default: "private:journal",
      sentence: "What the days are kept private under: a scope, held by the owner and by whoever is given it. Nothing, to keep them from nobody who may read the project.",
    },
  ],
  does: ["collection.ensure"],
  holds: ["projects"],
  ends: ["done"],
  cases: [
    {
      name: "the years first, each period after the one it names",
      view: { about: { folder: "notes", private: "private:journal" }, done: [] },
      answer: { do: [{ key: "years", do: "collection.ensure", with: {
        name: "years", store: "documents", at: "notes/years",
        fields: { title: { type: "text", required: true }, body: { type: "text" }, path: { type: "text" } },
        views: { all: { kind: "table" }, list: { kind: "list" } },
        history: {
          "record.created": "{actor} wrote it", "record.updated": "{actor} changed its {changed}",
          "record.commented": "{actor} said: {body}", "record.removed": "{actor} took it away",
        },
      } }] },
    },
  ],
};

// What is kept of a change to any of them.
var HISTORY = {
  "record.created": "{actor} wrote it",
  "record.updated": "{actor} changed its {changed}",
  "record.commented": "{actor} said: {body}",
  "record.removed": "{actor} took it away",
};

// Each period, the one it is in, and how it is laid out. The table comes
// first, which is where a row is opened into what names it; views are
// shown in the order of their names.
var PERIODS = [
  { name: "years" },
  { name: "quarters", in: ["year", "years"] },
  { name: "months", in: ["quarter", "quarters"] },
  { name: "weeks", in: ["month", "months"] },
  { name: "days", in: ["week", "weeks"], dated: true },
];

function table(about, period) {
  var fields = { title: { type: "text", required: true }, body: { type: "text" }, path: { type: "text" } };
  if (period.dated) fields.day = { type: "date" };
  if (period.in) fields[period.in[0]] = { type: "record", of: period.in[1] };
  var with_ = { name: period.name, store: "documents", at: about.folder + "/" + period.name, fields: fields };
  if (period.dated) {
    // Read by whoever holds this, and with that changed, spoken on and
    // heard of; nobody else is shown them by any way there is.
    with_.reads = about.private;
    with_.views = { calendar: { kind: "calendar", by: "day" }, table: { kind: "table" } };
  } else {
    with_.views = { all: { kind: "table" }, list: { kind: "list" } };
  }
  with_.history = HISTORY;
  return { key: period.name, do: "collection.ensure", with: with_ };
}

function next(view) {
  var about = view.about;
  var done = {};
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  var decided = [];
  // One after another: each names the one before it, which is there first.
  for (var at = 0; at < PERIODS.length; at++) {
    var period = PERIODS[at];
    decided.push(table(about, period));
    var made = done[period.name];
    if (!made || made.status === "in hand") return { do: decided };
    if (made.status === "failed") {
      return { do: decided.concat([{ key: "failed", do: "fail", with: { message: "step `" + period.name + "` failed: " + made.why } }]) };
    }
  }
  return { end: "done", said: { folder: about.folder, private: about.private } };
}
