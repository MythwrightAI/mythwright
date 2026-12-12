// A council's procedure of two questions (card 1076, P4 of docs/design/councils.md): a verdict, and where the seats
// approve, a score of how good what they approved is. A procedure is the blueprint a council's sessions run
// (`std/council`'s `procedure`); this one decides its questions and hands them to the session that ships
// (`std/council-session`), which asks each seat a ballot a question, counts each, and says each count where the
// council was asked.
//
// Load it while the daemon runs, and set a council to it; its next session runs it:
//
//   mw blueprint load examples/councils/two-questions.js
//   mw apply std/council --key council-shop-review --param channel=shop --param name=review \
//       --param 'seats=["agent:shop-architect", "agent:shop-critic"]' --param procedure=two-questions
//
// What each question says, its format, and what each outcome leads to are yours to change: a question is its
// `words`, a format (`outcome`, `yes`, `no`, `needed`, `scale`, `pass`, `least`; the council's where it says none)
// and `leads` (`{ "passed": 2 }`: question 2 next; any other outcome ends the session with this question's).

// What a council hands its procedure, each passed on as it came.
var HANDED = [
  "channel", "channel_name", "root", "asked", "asker", "asker_name", "council", "seats", "mode", "outcome", "needed",
  "yes", "no", "scale", "turns", "within", "waits", "project", "sessions", "seats_table", "room", "room_name", "ballots",
  "blind", "memory", "pass", "least",
];

// Each named as the session names it, with its usual there.
var USUAL = {
  asker_name: "", mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, turns: 6,
  within: "", waits: "1d", project: "", sessions: "", seats_table: "", room: "", room_name: "", ballots: false,
  blind: false, memory: "", pass: 0, least: 0,
};

// The kinds of what is handed that are not text.
var KINDS = { seats: "list", needed: "number", scale: "number", turns: "number", ballots: "flag", blind: "flag", pass: "number", least: "number" };

var meta = {
  name: "two-questions",
  description: "A council's procedure: a verdict, then, where it is approved, a score of how good it is.",
  takes: HANDED.map(function (name) {
    var take = { name: name, kind: KINDS[name] || "text", says: "As the council hands it to its procedure." };
    if (USUAL[name] !== undefined) take["default"] = USUAL[name];
    return take;
  }),
  ends: ["done"],
  cases: [
    {
      name: "hands the session a verdict, then a score where it is approved",
      view: { about: { root: "m1", asked: "@review look", outcome: "verdict", yes: "approve", no: "reject", needed: 0, scale: 10 }, done: [] },
      answer: { do: [{ key: "session", do: "call", with: { blueprint: "std/council-session", as: "questions-m1", with: {
        root: "m1", asked: "@review look", outcome: "verdict", yes: "approve", no: "reject", needed: 0, scale: 10,
        questions: [
          { words: "", outcome: "verdict", yes: "approve", no: "reject", needed: 0, leads: { passed: 2 } },
          { words: "It was approved. Now say how good it is.", outcome: "score", scale: 10 },
        ],
      } } }] },
    },
    {
      name: "ends with what the session came to",
      view: { about: { root: "m1", asked: "@review look", outcome: "verdict" },
        done: [{ key: "session", status: "ended", output: { came: "scored", says: "Scored 8 of 10.", figures: { mean: 8 } } }] },
      answer: { end: "done", said: { came: "scored", says: "Scored 8 of 10.", figures: { mean: 8 } } },
    },
  ],
};

function next(view) {
  var about = view.about || {};
  var handed = {};
  HANDED.forEach(function (name) {
    if (about[name] !== undefined) handed[name] = about[name];
  });
  // The council's own verdict, then a score of what it approved.
  handed.questions = [
    { words: "", outcome: "verdict", yes: about.yes || "approve", no: about.no || "reject", needed: about.needed || 0, leads: { passed: 2 } },
    { words: "It was approved. Now say how good it is.", outcome: "score", scale: 10 },
  ];
  var asked = { key: "session", do: "call", with: { blueprint: "std/council-session", as: "questions-" + about.root, with: handed } };
  var done = (view.done || []).filter(function (one) { return one.key === "session"; })[0];
  if (!done || done.status === "in hand") return { do: [asked] };
  if (done.status === "failed") return { do: [asked, { key: "failed", do: "fail", with: { message: done.why || "the session failed" } }] };
  return { end: "done", said: done.output || {} };
}
