// std/spaced: a table's rows studied as flashcards, each given the day it
// is next to be studied from how it was graded. Applied to a table with a
// day it is due, an interval, an ease and a grade (each named by a
// setting, with the usual names as their defaults), it hears its rows
// written: a row whose grade is set has its next interval and ease worked
// out, its due day set to today and that many days in the zone it is
// told, and its grade cleared, in one write that its history says
// ("studied: good, next in 6 days"). A row with no due day is due now,
// and needs nothing written. Whoever studies grades a row and nothing
// else: the Study layout of a table, `mw study`, or anything that writes
// the cell.
//
// The scheduling is SM-2 as most people know it from flashcard programs,
// with its first steps fixed and the four grades it is usually given:
//
//   I is the row's interval in days (none for a new row), E its ease (2.5
//   for a new row, and never under 1.3).
//   again  next in 1 day;                               E - 0.20
//   hard   next in I x 1.2 (1 day for a new row);       E - 0.15
//   good   next in 1 day for a new row, 3 after 1 day,
//          else I x E;                                  E
//   easy   next in 3 days for a new row, else what good
//          gives x 1.3;                                 E + 0.15
//
// Days are rounded to whole days; good and easy always come at least a day
// later than the interval before them, and nothing is put off more than a
// hundred years. A day is the shortest step there is, since the row keeps
// a day and not a time: a row graded again is due tomorrow.
//
// It counts what was said of each row and decides nothing about it: the
// grade is whoever studies it's to give.
//
//   mw apply std/spaced --project maths --key spaced-flashcards \
//     --param project=maths --param table=flashcards --param zone=Europe/Zagreb

var GRADES = ["again", "hard", "good", "easy"];

// The scheduling, as a table: the grade (by its place among the four), the
// interval and ease a row had, and the interval and ease it comes to.
var SCHEDULED = [
  // A new row.
  [2, null, null, 1, 2.5],
  [3, null, null, 3, 2.65],
  [1, null, null, 1, 2.35],
  [0, null, null, 1, 2.3],
  // Its first steps.
  [2, 1, 2.5, 3, 2.5],
  [3, 1, 2.5, 4, 2.65],
  [2, 3, 2.5, 8, 2.5],
  [2, 6, 2.5, 15, 2.5],
  [3, 6, 2.5, 20, 2.65],
  [1, 10, 2.5, 12, 2.35],
  [0, 30, 2.5, 1, 2.3],
  // The ease never goes under 1.3, and good always comes a day later at least.
  [0, 4, 1.4, 1, 1.3],
  [0, 4, 1.3, 1, 1.3],
  [2, 2, 1.3, 3, 1.3],
  [1, 2, 1.3, 2, 1.3],
  // An ease written under the floor is read as the floor; nothing is put off past a hundred years.
  [2, 10, 0.5, 13, 1.3],
  [3, 30000, 2.5, 36500, 2.65],
];

var meta = {
  name: "std/spaced",
  version: 1,
  description: "A table's rows studied as flashcards: a row graded is given the day it is next due, by SM-2.",
  takes: [
    { name: "project", label: "Project", kind: "text", says: "The project whose table it is." },
    { name: "table", label: "Table", kind: "text", says: "The table whose rows are studied, by its name." },
    { name: "due", label: "Due", kind: "text", default: "due", says: "The date field a row is next due on; a row that says none is due now." },
    { name: "interval", label: "Interval", kind: "text", default: "interval", says: "The number field a row's interval is kept in, in days." },
    { name: "ease", label: "Ease", kind: "text", default: "ease", says: "The number field a row's ease is kept in: how much longer each interval is than the one before." },
    { name: "grade", label: "Grade", kind: "text", default: "grade", says: "The field a row is graded in, cleared once its next day is set." },
    { name: "grades", label: "Grades", kind: "list", default: GRADES, says: "The four words a row is graded with, from forgotten to easy: again, hard, good, easy." },
    { name: "zone", label: "Zone", kind: "text", default: "UTC", says: "The zone a day is counted in, by its name in the zone database, such as `Europe/Zagreb`." },
  ],
  // Each row in its own turn: two grades of one row are worked out one after the other.
  hears: [
    { name: "graded", on: "record.updated", where: { project: "${params.project}", collection: "${params.table}" }, turn: "${event.data.id}" },
    { name: "added", on: "record.created", where: { project: "${params.project}", collection: "${params.table}" }, turn: "${event.data.id}" },
  ],
  does: ["collection.history", "record.get", "day.after", "record.update"],
  holds: ["projects", "records"],
  ends: ["on"],
  cases: [
    {
      name: "as it is applied, the table keeps the history of a change to its rows",
      view: { about: about(), done: [] },
      answer: { do: [{ key: "history", do: "collection.history", with: { project: "maths", collection: "flashcards", history: { "record.updated": "" } } }] },
    },
    {
      name: "passes by a change that is not of the grade, reading nothing",
      view: { about: about(), heard: { topic: "record.updated", data: { id: "maths-flashcards-1", changed: ["answer"] } }, done: [] },
      answer: { end: "on", said: {} },
    },
    {
      name: "reads the row whose grade was changed",
      view: { about: about(), heard: graded(), done: [] },
      answer: { do: [read()] },
    },
    {
      name: "passes by a row whose grade is empty, or no word of the four",
      view: { about: about(), heard: graded(), done: [{ key: "row", do: "record.get", status: "ended", output: { data: { grade: "maybe" } } }] },
      answer: { end: "on", said: {} },
    },
    {
      name: "fields named otherwise are read and written by their names",
      view: {
        about: about({ due: "next", interval: "gap", ease: "factor", grade: "how", grades: ["no", "barely", "yes", "easily"], zone: "Europe/Zagreb" }),
        heard: { topic: "record.updated", data: { id: "maths-flashcards-1", changed: ["how"] } },
        done: [
          { key: "row", do: "record.get", status: "ended", output: { data: { how: "yes", gap: 6, factor: 2 } } },
          { key: "day", do: "day.after", status: "ended", output: { today: "2026-11-29", day: "2026-12-11" } },
        ],
      },
      answer: {
        do: [
          read(),
          { key: "day", do: "day.after", with: { days: 12, zone: "Europe/Zagreb" } },
          {
            key: "studied",
            do: "record.update",
            with: {
              id: "maths-flashcards-1",
              fields: { next: "2026-12-11", gap: 12, factor: 2, how: null },
              worded: { how: "studied: yes, next in 12 days", next: "", gap: "", factor: "" },
            },
          },
        ],
      },
    },
    {
      name: "ends with what the row came to once it is written",
      view: {
        about: about(),
        heard: graded(),
        done: [
          { key: "row", do: "record.get", status: "ended", output: { data: { grade: "good" } } },
          { key: "day", do: "day.after", status: "ended", output: { today: "2026-11-29", day: "2026-11-30" } },
          { key: "studied", do: "record.update", status: "ended", output: {} },
        ],
      },
      answer: { end: "on", said: { due: "2026-11-30", interval: 1, ease: 2.5 } },
    },
  ].concat(SCHEDULED.map(scheduledCase)),
};

// What the cases are applied with, with anything of `more` over the usual.
function about(more) {
  var given = { project: "maths", table: "flashcards", due: "due", interval: "interval", ease: "ease", grade: "grade", grades: GRADES, zone: "UTC" };
  for (var name in more || {}) given[name] = more[name];
  return given;
}

function graded() {
  return { topic: "record.updated", data: { id: "maths-flashcards-1", changed: ["grade"] } };
}

function read() {
  return { key: "row", do: "record.get", with: { id: "maths-flashcards-1" } };
}

// A case of the table above: the row as it was and graded, and what is decided of it.
function scheduledCase(line) {
  var grade = GRADES[line[0]];
  var row = { grade: grade };
  if (line[1] !== null) row.interval = line[1];
  if (line[2] !== null) row.ease = line[2];
  var days = line[3];
  return {
    name: grade + " after " + (line[1] === null ? "nothing" : line[1] + " days at " + line[2]) + " is next in " + days,
    view: {
      about: about(),
      heard: graded(),
      done: [
        { key: "row", do: "record.get", status: "ended", output: { data: row } },
        { key: "day", do: "day.after", status: "ended", output: { today: "2026-11-29", day: "the day" } },
      ],
    },
    answer: {
      do: [
        read(),
        { key: "day", do: "day.after", with: { days: days, zone: "UTC" } },
        {
          key: "studied",
          do: "record.update",
          with: {
            id: "maths-flashcards-1",
            fields: { due: "the day", interval: days, ease: line[4], grade: null },
            worded: { grade: "studied: " + grade + ", next in " + inDays(days), due: "", interval: "", ease: "" },
          },
        },
      ],
    },
  };
}

// The longest a row is put off: a hundred years.
var MOST = 36500;
var FLOOR = 1.3;

// A number a cell holds, or nothing where it holds none.
function numberOf(value) {
  if (typeof value === "number" && isFinite(value)) return value;
  if (typeof value === "string" && value.trim() !== "" && isFinite(Number(value))) return Number(value);
  return null;
}

// What a row graded `grade` (its place among the four) after `interval`
// days at `ease` comes to: its next interval, in days, and its ease.
function schedule(grade, interval, ease) {
  var was = Math.max(0, Math.round(numberOf(interval) || 0));
  var e = numberOf(ease);
  e = e === null ? 2.5 : Math.max(FLOOR, e);
  var good = was === 0 ? 1 : was === 1 ? 3 : Math.max(was + 1, Math.round(was * e));
  var next;
  var now = e;
  if (grade === 0) {
    next = 1;
    now = e - 0.2;
  } else if (grade === 1) {
    next = was === 0 ? 1 : Math.max(1, Math.round(was * 1.2));
    now = e - 0.15;
  } else if (grade === 2) {
    next = good;
  } else {
    next = was === 0 ? 3 : Math.max(was + 1, Math.round(good * 1.3));
    now = e + 0.15;
  }
  return { interval: Math.min(MOST, next), ease: Math.round(Math.max(FLOOR, now) * 100) / 100 };
}

function inDays(days) {
  return days === 1 ? "1 day" : days + " days";
}

var WAIT = {};

function next(view) {
  var about = view.about || {};
  var heard = view.heard || {};
  var done = view.done || [];
  var decided = [];
  function need(key, does, given) {
    decided.push({ key: key, do: does, with: given });
    for (var i = 0; i < done.length; i++) {
      if (done[i].key !== key || done[i].status === "in hand") continue;
      if (done[i].status === "failed") {
        decided.push({ key: "failed-for", do: "fail", with: { message: "step `" + key + "` failed: " + (done[i].why || "") } });
        throw WAIT;
      }
      return done[i].output || {};
    }
    throw WAIT;
  }
  try {
    // As it is applied: the table says in its history what is done to its rows.
    if (!heard.topic) {
      need("history", "collection.history", { project: about.project, collection: about.table, history: { "record.updated": "" } });
      return { end: "on" };
    }
    var data = heard.data || {};
    // A change that is not of the grade is none of this: its own write among them.
    if (heard.topic === "record.updated" && (data.changed || []).indexOf(about.grade) < 0) return { end: "on", said: {} };
    var row = need("row", "record.get", { id: data.id }).data || {};
    var grades = about.grades || GRADES;
    var grade = grades.indexOf(row[about.grade]);
    if (typeof row[about.grade] !== "string" || grade < 0) return { end: "on", said: {} };
    var then = schedule(grade, row[about.interval], row[about.ease]);
    var day = need("day", "day.after", { days: then.interval, zone: about.zone }).day;
    var fields = {};
    fields[about.due] = day;
    fields[about.interval] = then.interval;
    fields[about.ease] = then.ease;
    fields[about.grade] = null;
    // Said once, of the grade, which every such write changes: the rest is said with it.
    var worded = {};
    worded[about.grade] = "studied: " + grades[grade] + ", next in " + inDays(then.interval);
    worded[about.due] = "";
    worded[about.interval] = "";
    worded[about.ease] = "";
    need("studied", "record.update", { id: data.id, fields: fields, worded: worded });
    return { end: "on", said: { due: day, interval: then.interval, ease: then.ease } };
  } catch (e) {
    if (e === WAIT) return { do: decided };
    throw e;
  }
}
