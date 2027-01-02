// std/council: a member of a channel that is several seats asked one thing,
// whose answers are counted. Somebody says `@<name> <what to look at>` in the
// channel, and a session is held in a thread under that message
// (`std/council-session`): each seat answers there, and what they came to
// is said there by the council and told to whoever asked, in their inbox.
//
// Its params are its settings: who sits on it (`seats`), whether they
// answer each for itself or talk it over first (`mode`), what they are
// counted as (`outcome`), and which agents may ask it beside people
// (`askers`, version 4, card 1193: none unless said, so a council set as
// before is asked only by a person as before). Set again, they hold from
// the next session.
//
// Version 5 (decision 0029): a message an agent said for a person under a
// grant they gave, which names this council alone (the message's `naming`
// is its name, the route having held the message to naming that member and
// nobody else), is that person's ask, through the agent: the session is
// asked by them (`asker`), named "Ada · through helper", and what it comes
// to is told to them, and said in the thread, which the agent reads. Never
// where the agent sits on it. With no `for`, it decides as version 4.
//
// Version 6 (card 1076, P1 of `docs/design/councils.md`): a council is the
// one member of it in its channel. As it is applied it makes sure of its
// **room**, an open channel of its channel's project (or of none) named
// after the channel and itself (`shop-review-room`), and each session asks
// its seats there, each in the thread of a ballot of its own, so its
// channel's thread holds only what the council says. A council applied
// under 5 or before, not applied again since, keeps no room, and its
// sessions ask their seats in the asking thread as before; applied again
// (its Settings… saved, or `mw apply` under its key), it makes its room.
//
//   mw apply std/council --key council-shop-review --param channel=shop \
//       --param name=review --param 'seats=["agent:shop-architect", "agent:shop-reviewer"]'
//
// and then, in #shop:  @review review this change: the branch shop-12
//
// An agent's seat is a turn of that agent, in its project's folder as any of
// its turns in the channel is, so a branch, a commit or a file of the
// project's repository named in what was asked is there for it to read.
//
// Its sessions and its seats' answers are rows of two tables of its channel's
// project that every council of the project keeps its own in (version 3,
// card 962), written by their sessions and by nobody by hand (`by_hand:
// false`): Review councils, a row a session (what was asked and by whom,
// what it was about, which round of that it is, what it came to and what
// changed since the round before), and Review council seats, a row a seat's
// answer (who, the word and the reason, and the word the round before). Each
// row says its council (`council`), and each table has a view of the
// council's rows alone (`@<name>`, `council.carried`). Declared as it is
// applied. A council that kept tables of its own before (version 2,
// `<channel>-<name>-sessions` and `-seats`) has their rows carried into these
// once, as the daemon starts or as it is next asked, and the emptied tables
// go to the Trash; while one of its sessions is under way, it keeps writing
// where that one began, and carries them the next time. A council of a
// channel that is no project's keeps none.
//
// Version 7 (card 1076, P2): applied, it keeps its sessions and its seats'
// ballots in two other tables of its project, Council sessions
// (`council-sessions`) and Ballots (`council-ballots`), each declared kept
// to whoever holds `private:councils` (`reads`), which the usual agent does
// not and the owner does by role; so applying a council of a project takes
// holding it, and one applied by somebody who does not is refused, saying
// so, and goes on as it was. Its sessions are handed `ballots`
// (`std/council-session` 5). The tables of version 3 are left as they are:
// a council not applied again since goes on writing them.
//
// Version 8 (card 1076, P3): a council may be **blind** (`blind`): each
// agent that sits answers in a channel of its project kept to it and whoever
// applied the council, its seat channel (`@review in #shop · ann`), made and
// the agent brought in to answer there by the session that hands it a
// ballot (`std/council-session` 6), so no seat reads another's words, turns
// or events. What keeps them apart is walls: an agent with no wall, or whose
// sign-in cannot be told from what it is asked, is in no kept channel, so a
// council set `blind = yes` with such a seat is refused, saying which and
// what to do; and so is one with a person's seat, one that talks it over
// first (`discuss`), one of a channel that is no project's, and one applied
// by somebody who may not bring agents in (`agents:write`). Left to its
// usual (`blind` empty), it is blind where every seat can be kept apart and
// open otherwise, and keeps why (`open_because`). `blind = no` is open, as 7
// was. A council of 7 not applied again since is open, and its sessions do
// as 5 did.
//
// Version 9 (card 1076, P4): its sessions run its **procedure**
// (`procedure`), the blueprint named: `std/council-session` as it ships, or
// one of a person's own, loaded while the daemon runs (`mw blueprint load`),
// which the next session runs; a session under way finishes on what it began
// with. Each is handed what a seat's ballot hands it of the round before
// (`memory`: `own`, its usual; `fresh`; `all`) and a score's bar (`pass`,
// `least`). A procedure that cannot be started is said in the asking thread,
// with what to do. A council of 8 not applied again since (kept with no
// `procedured`) starts `std/council-session` and hands it none of these, as 8
// did.
//
// Version 10 (card 1076, P5): its **discussion** (`discussion`): `none`,
// `asked` (each seat is asked first whether to talk it over; more than half
// saying so, its agents do) or `always`; empty, as `mode` says (`discuss` is
// `always`). Said, it is handed to its sessions, and either way of talking
// takes two agents at least. A blind council talks it over too: in its room,
// which anybody who reads channels reads, each seat's vote after it a ballot
// in its own channel carrying what was said, so it is no longer refused.
//
// Version 11 (card 1076, P6): who words its report (`reporter`): the bot,
// its count alone; or a **captain** (`agent:<name>`), asked once the last
// question has closed and handed every ballot, by seat name or by number
// (`captain_sees`), whose words are said under the count, marked as its
// own: it coordinates and may push back, and does not vote. Blind, its
// captain is kept apart as a seat is, so it is asked whether it may be.
// `report = count` tells the asking thread each seat's word without its
// reasons. Said otherwise than their usual, each is handed to its sessions.
//
// Version 12 (card 1076, P7): a seat may be of a role (`role:<word>`) or a
// list (`among:<name> <name> …`), drawn once a session (`pick`: `random`,
// its usual, or `first`, `turn`, `least`, `rank`), never twice in one
// session and never its captain; named seats that repeat an agent are
// refused. Blind, its named agents are asked whether they may sit blind as
// before, and a drawn seat passes over any agent that may not.
//
// Version 13 (card 1334): what its captain writes is kept with its session,
// in the Council sessions it declares (`captain`, who; `captain_said`, its
// words, or why it wrote none), read under `private:councils` as the rest of
// that table is. Its tables say so (`captains`), and its sessions are handed
// `captain_kept` where it has a captain. A council of 12 not applied again
// since keeps a table without them, and its sessions write none, as 12 did.
//
// Version 15: named in its channel by an agent it does not take asks from
// (none among its `askers`, and none that sits on it), it says so under the
// message, with who may ask it and its seats to name instead, so that
// nobody waits on a session that was never held; not where it says it for a
// person under a grant, which is held to what the grant names. A saying that fails
// leaves the council as it was. Version 14 is answered by this one: it did
// nothing in that case, and keeps nothing this changes.

// The project's tables of every council's sessions and seats' answers (version 3): named before what its cases are
// worked out from.
var SESSIONS = "review-councils";
var SEATS = "review-council-seats";
// Those of version 7, kept to whoever holds the scope they are read under.
var KEPT_SESSIONS = "council-sessions";
var BALLOTS = "council-ballots";
var PRIVATE = "private:councils";
// How a council that may be blind is open instead, set so or by its usual (version 8).
var OPEN = "make the council open (`blind` = `no`)";
// What a seat may be handed of the round before (version 9).
var MEMORIES = ["own", "fresh", "all"];
// How a council talks it over (version 10); empty, as `mode` says.
var DISCUSSIONS = ["", "none", "asked", "always"];
// How a captain is handed the ballots, and what the asking thread is told (version 11).
var SEES = ["named", "numbered"];
// How a seat of a role or a list is drawn (version 12).
var PICKS = ["random", "first", "turn", "least", "rank"];
var REPORTS = ["reasons", "count"];

// The agent a council's `reporter` names as its captain; nothing where it is the bot, and `null` where it is neither.
function captainNamed(reporter) {
  var said = String(or(reporter, "bot")).trim();
  if (said === "bot" || said === "") return "";
  return /^agent:[^\s]+$/.test(said) ? said.slice("agent:".length) : null;
}

// What it says under a message of an agent it does not take asks from (version 15): that nobody was asked, who may
// ask it, and the seats to name instead.
function unasked(kept, author) {
  var askers = (kept.askers || []).map(function (one) { return String(one).replace(/^agent:/, ""); });
  // Nobody is named with an `@` here: a name said so would ask them.
  var seats = (kept.seats || []).filter(function (seat) { return seat.kind === "agent" || seat.kind === "person"; })
    .map(function (seat) { return seat.who; });
  var who = askers.length ? "people and " + askers.join(", ") : "people alone";
  return "The council " + kept.called + " was not asked, and held no session: it is asked by " + who + " (its `askers`), and " +
    author + " is not among them." + (seats.length ? " To ask its seats, name them: " + seats.join(", ") + "." : "");
}

function or(value, otherwise) {
  return value === undefined || value === null ? otherwise : value;
}

var meta = {
  name: "std/council",
  process_name: "@${params.name}",
  // 14: each setting says what a person reads it as (`label`), in the words the New council window asks it in, so its
  // Settings ask how many must approve and not `needed (number)`. 15: an agent it does not take asks from is told so.
  version: 15,
  description: "A member of a channel made of several seats, asked one thing with an @, whose answers are counted.",
  takes: [
    { name: "channel", label: "Channel", kind: "text", says: "The channel it is a member of." },
    { name: "name", label: "Name", kind: "text", default: "council", says: "What it is called. People ask it as @name." },
    {
      name: "seats", label: "Who sits on it", kind: "list",
      says: "Who sits on it, each `agent:<name>` (a turn of that agent), `role:<word>` (any agent of that role, drawn each session), `among:<name> <name>` (one of them, drawn each session), `person:<handle>` (asked in their inbox) or `bot:<command>` (what the command prints).",
    },
    {
      name: "askers", label: "Which agents may ask it", kind: "list", default: [],
      says: "Which agents may ask it beside people, each `agent:<name>`; an agent that sits on it may not. None, if empty: only a person asks it.",
    },
    { name: "mode", choices: ["independent", "discuss"], label: "How they answer", kind: "text", default: "independent", says: "`independent`: each seat answers for itself. `discuss`: its agents talk it over in the thread first, then each answers." },
    { name: "outcome", choices: ["verdict", "score", "summary"], label: "What it comes to", kind: "text", default: "verdict", says: "What the answers are counted as: a `verdict` (approved or not), a `score`, or a `summary` of what each said." },
    { name: "needed", label: "How many must approve", kind: "number", default: 0, says: "Of a verdict: how many seats have to approve. More than half, if 0." },
    { name: "yes", label: "The word for approving", kind: "text", default: "approve", says: "Of a verdict: the word a seat approves with." },
    { name: "no", label: "The word for rejecting", kind: "text", default: "reject", says: "Of a verdict: the word a seat says it should not be with." },
    { name: "scale", label: "The highest score", kind: "number", default: 10, says: "Of a score: the highest there is." },
    { name: "turns", label: "How many turns they talk it over", kind: "number", default: 6, says: "In `discuss`: how many turns its agents take before each answers, at most; from 1 to 20." },
    { name: "within", label: "How long each has to answer", kind: "text", default: "", says: "How long an agent's seat may take, as `30m`; past it, it has not answered. None, if empty." },
    { name: "waits", label: "How long a person is waited for", kind: "text", default: "1d", says: "How long a person's seat is waited for, as `4h`; past it, they have not answered." },
    {
      name: "blind", choices: ["", "yes", "no"], label: "Where each answers", kind: "text", default: "",
      says: "`yes`: each agent that sits answers in a channel of its own, kept to it and whoever applied the council, and reads no other seat's answer; it takes walls, agents for every seat, `independent` answers and `agents:write`. `no`: every seat answers in the council's room, which anybody who reads channels reads. Empty: blind where every seat can be kept apart, else open.",
    },
    { name: "procedure", label: "What each session runs", kind: "text", default: "std/council-session", offers: "blueprints", says: "The blueprint each session runs: the one that ships, or one of your own, loaded with `mw blueprint load`. The next session runs it; one under way finishes as it began." },
    { name: "memory", choices: MEMORIES, label: "What a seat is handed of the round before", kind: "text", default: "own", says: "What a seat is handed of the round before about the same thing: `own`, its own word and reason; `fresh`, nothing; `all`, every seat's reasons, named by nobody." },
    { name: "pass", label: "The least mean score that passes", kind: "number", default: 0, says: "Of a score: the least mean that passes it. None, if 0." },
    { name: "least", label: "How many scores it takes", kind: "number", default: 0, says: "Of a score: how many scores it takes to be counted; more than half of the seats where `pass` is said, if 0." },
    { name: "pick", choices: PICKS, label: "How a drawn seat is chosen", kind: "text", default: "random", says: "How a seat of a role or a list is drawn each session among those left: `random`, `first` (the one brought up first), `turn` (each in turn), `least` (the one given the least so far) or `rank`." },
    { name: "reporter", label: "Who reports", kind: "text", default: "bot", says: "Who words its report: `bot`, its count alone; or `agent:<name>`, a captain, which does not vote, is handed every ballot once the last question has closed, and whose words are said under the count, marked as its own." },
    { name: "captain_sees", choices: SEES, label: "How the captain is handed the ballots", kind: "text", default: "named", says: "How its captain is handed the ballots: `named`, each by its seat's name; `numbered`, by its number." },
    { name: "report", choices: REPORTS, label: "What the asking thread is told", kind: "text", default: "reasons", says: "What the asking thread is told: `reasons`, each seat's word and why; `count`, each seat's word alone, its reasons left in the ballots." },
    { name: "discussion", choices: DISCUSSIONS, label: "Whether they talk it over", kind: "text", default: "", says: "`none`: each seat answers alone. `asked`: each is asked first whether to talk it over, and more than half saying so, its agents do. `always`: its agents talk it over first, in a thread of its room. Empty: as `mode` says." },
  ],
  // A channel may be a project's or nobody's, whatever this was applied
  // for: so it hears the whole factory, and holds itself to its own.
  // And as the daemon starts, to carry what it kept before into its project's tables of councils (version 3).
  hears: [{ name: "asked", on: "channel.message", scope: "fleet" }, { name: "started", on: "system.started" }],
  does: ["council.seated", "channel.ensure", "channel.join", "channel.leave", "collection.ensure", "council.carried", "channel.may_bring",
    "channel.post"],
  ends: ["on"],
  stops: [{ do: "channel.leave", with: { channel: "${state.channel}", name: "${params.name}", kind: "council" } }],
  // Its cases are in `cases/council.js`, put before this text as it ships (`behaviours::SCRIPTS`).
  cases: cases(),
};

var WAIT = {};

// Every council's sessions: a row each, written by the session (`std/council-session`).
function sessionsTable(project) {
  return {
    project: project, name: SESSIONS, title: "Review councils", by_hand: false,
    description: "Each time a council of the project was asked: which, what, by whom, about what and which round of it, and what its seats came to.",
    fields: {
      title: { type: "text", required: true },
      council: { type: "text" },
      asked_by: { type: "actor" },
      about: { type: "text" },
      round: { type: "number" },
      outcome: { type: "choice", of: ["asking", "passed", "failed", "undecided", "scored", "unscored", "answered", "unanswered"],
        colours: { asking: "blue", passed: "green", failed: "red", undecided: "grey", scored: "green", unscored: "grey", answered: "green", unanswered: "grey" } },
      came_to: { type: "text" },
      since_last_round: { type: "text" },
      counted_as: { type: "choice", of: ["verdict", "score", "summary"], colours: { verdict: "blue", score: "purple", summary: "grey" } },
      talked_over: { type: "flag" },
      seats: { type: "number" },
      cost: { type: "number" },
      channel: { type: "text", hidden: true },
      thread: { type: "text", hidden: true },
    },
    groups: [
      { Asked: ["title", "council", "asked_by", "about", "round"] },
      { "Came to": ["outcome", "came_to", "since_last_round"] },
      { How: ["counted_as", "talked_over", "seats", "cost"] },
    ],
    views: { all: { kind: "table" } },
  };
}

// Every council's seats' answers: a row a seat of each session.
function seatsTable(project) {
  return {
    project: project, name: SEATS, title: "Review council seats", by_hand: false,
    description: "What each seat of each council of the project answered in each session: its word and its reason, and its word the round before.",
    fields: {
      title: { type: "text", required: true },
      council: { type: "text" },
      session: { type: "record", of: SESSIONS },
      kind: { type: "choice", of: ["agent", "person", "command"], colours: { agent: "blue", person: "green", command: "grey" } },
      round: { type: "number" },
      about: { type: "text" },
      word: { type: "text" },
      word_before: { type: "text" },
      reason: { type: "text" },
      answered: { type: "flag" },
      cost: { type: "number" },
      seconds: { type: "number" },
    },
    groups: [
      { Seat: ["title", "council", "kind", "session", "round", "about"] },
      { Said: ["word", "word_before", "reason", "answered"] },
      { Took: ["cost", "seconds"] },
    ],
    views: { all: { kind: "table" } },
  };
}

// Every council's sessions, kept to whoever holds `private:councils` (version 7): a row each, as version 3's.
function keptSessionsTable(project) {
  var table = sessionsTable(project);
  table.name = KEPT_SESSIONS;
  table.title = "Council sessions";
  table.reads = PRIVATE;
  table.description = "Each time a council of the project was asked: which, what, by whom, about what and which round of it, what its seats came to, and what its captain wrote. Kept to whoever holds private:councils.";
  // What its captain wrote (version 13): kept here, read as the rest of the session is.
  table.fields.captain = { type: "text" };
  table.fields.captain_said = { type: "text" };
  table.groups = table.groups.concat([{ Captain: ["captain", "captain_said"] }]);
  return table;
}

// Every ballot a council of the project handed a seat (version 7): a row each, written as it is handed and written
// what the seat came to as its session ends; kept to whoever holds `private:councils`.
function ballotsTable(project) {
  return {
    project: project, name: BALLOTS, title: "Ballots", by_hand: false, reads: PRIVATE,
    description: "Each ballot a council of the project handed a seat: what it was handed, by when, and what the seat said. Kept to whoever holds private:councils.",
    fields: {
      title: { type: "text", required: true },
      council: { type: "text" },
      session: { type: "record", of: KEPT_SESSIONS },
      seat: { type: "number" },
      question: { type: "number" },
      kind: { type: "choice", of: ["agent", "person", "command"], colours: { agent: "blue", person: "green", command: "grey" } },
      round: { type: "number" },
      about: { type: "text" },
      format: { type: "text" },
      handed: { type: "text" },
      within: { type: "text" },
      status: { type: "choice", of: ["handed", "answered", "unanswered"], colours: { handed: "blue", answered: "green", unanswered: "grey" } },
      word: { type: "text" },
      word_before: { type: "text" },
      reason: { type: "text" },
      asked_again: { type: "flag" },
      program: { type: "text" },
      model: { type: "text" },
      cost: { type: "number" },
      seconds: { type: "number" },
    },
    groups: [
      { Handed: ["title", "council", "kind", "session", "seat", "question", "round", "about", "format", "handed", "within"] },
      { Said: ["status", "word", "word_before", "reason", "asked_again"] },
      { Took: ["program", "model", "cost", "seconds"] },
    ],
    views: { all: { kind: "table" } },
  };
}

// Declares the project's tables of sessions and ballots kept to whoever holds `private:councils` (version 7), and
// gives the council its views of them; refused, it says what applying it takes.
function privately(s, project, called) {
  var refused = "@" + called + " keeps its sessions and ballots in two tables of " + project + " kept to whoever holds `" + PRIVATE +
    "` (Council sessions and Ballots), which whoever applies it must hold";
  s.need("sessions-table", "collection.ensure", keptSessionsTable(project), refused);
  s.need("ballots-table", "collection.ensure", ballotsTable(project), refused);
  s.need("carried", "council.carried", { project: project, council: called, sessions: KEPT_SESSIONS, seats: BALLOTS });
  return { project: project, sessions: KEPT_SESSIONS, seats: BALLOTS, view: "@" + called, captains: true };
}

// Declares the project's tables of councils, gives the council its views of them and carries into them what it kept
// in tables of its own before (`was`), the keys of its steps beginning with `at`: the tables it keeps its sessions in
// now, which are those it kept before while one of its sessions is under way.
function declared(s, at, project, called, was) {
  s.need(at + "sessions-table", "collection.ensure", sessionsTable(project));
  s.need(at + "seats-table", "collection.ensure", seatsTable(project));
  var from = was && was.sessions && was.sessions !== SESSIONS ? was : null;
  var carried = s.need(at + "carried", "council.carried", {
    project: project, council: called, sessions: SESSIONS, seats: SEATS,
    from_sessions: from ? from.sessions : "", from_seats: from ? from.seats || "" : "",
  });
  if (from && carried.carried === false) return was;
  return { project: project, sessions: SESSIONS, seats: SEATS, view: "@" + called };
}

// Its room (version 6): an open channel of its channel's project, or of none, where its seats are asked, each in the
// thread of its ballot, and which anybody who reads channels reads.
function roomOf(channel, called, project) {
  var room = { name: channel.name + "-" + called + "-room", topic: "Where the seats of @" + called + " in #" + channel.name + " answer, a ballot each." };
  if (project) room.project = project;
  return room;
}

// Whether what it keeps of its tables is of the project's tables of councils, of version 3 or 7.
function current(tables) {
  return !!tables && (tables.sessions === SESSIONS || tables.sessions === KEPT_SESSIONS);
}

// What `blind` says (version 8): `yes`, `no`, or `usual` (blind where every seat can be kept apart); else nothing.
function blindOf(said) {
  if (said === true || said === "yes" || said === "true") return "yes";
  if (said === false || said === "no" || said === "false") return "no";
  if (said === undefined || said === null || said === "") return "usual";
  return null;
}

// Whether a council may be blind (version 8), as `seats` and `about` say it and as it is applied: nothing where it
// may, else why not (`why`, a sentence to go on from "@<name> is blind, each seat answering in a channel kept to
// it, and "), and where blind was in reach of its usual, what kept it open (`because`). Each agent that sits is
// asked whether it could be in a channel kept to its members, and whether whoever applies it may bring one in, only
// once nothing else says no.
function apart(s, about, seated, project, channel) {
  var people = seated.filter(function (seat) { return seat.kind === "person"; });
  if (people.length) {
    return { why: "a person cannot sit blind yet (" + people.map(function (seat) { return "@" + seat.who; }).join(", ") + "): take their seat away, or " + OPEN };
  }
  if (!project) return { why: "#" + channel + " is no project's, whose seat channels would be of none: " + OPEN };
  // Its named agents are asked of now; a seat drawn each session passes over any that may not sit blind (version 12).
  var agents = seated.filter(function (seat) { return seat.kind === "agent"; }).map(function (seat) { return seat.who; });
  var drawn = seated.some(function (seat) { return seat.kind === "role" || seat.kind === "among"; });
  if (!agents.length && !drawn) return { why: "it has no agent's seat to keep apart: " + OPEN };
  // Its captain is kept apart as a seat is (version 11).
  var captain = captainNamed(about.reporter);
  if (captain && agents.indexOf(captain) < 0) agents.push(captain);
  var may = s.need("blind", "channel.may_bring", { agents: agents });
  var out = (may.out || [])[0];
  if (out) return { why: out.why + ", and " + out.rule + ". " + out.way + "; or " + OPEN, because: out.why + ", and " + out.rule };
  var takes = "whoever applies it brings each seat's agent into its channel, which takes `agents:write`";
  if (!may.held) return { why: takes + ": apply it as somebody who holds it, or " + OPEN, because: takes };
  return null;
}

function steps(view) {
  var decided = [];
  var done = view.done || [];
  function find(key) {
    for (var i = 0; i < done.length; i++) if (done[i].key === key) return done[i];
    return null;
  }
  return {
    decided: decided,
    find: find,
    // Refused, it fails saying `refused` where that is said, else which step failed.
    need: function (key, does, given, refused) {
      decided.push({ key: key, do: does, with: given });
      var one = find(key);
      if (!one || one.status === "in hand") throw WAIT;
      if (one.status === "failed") {
        var said = refused ? refused + ": " + (one.why || "") : "step `" + key + "` failed: " + (one.why || "");
        decided.push({ key: "failed-for", do: "fail", with: { message: said } });
        throw WAIT;
      }
      return one.output || {};
    },
  };
}

function next(view) {
  var s = steps(view);
  var about = view.about || {};
  var kept = view.kept || {};
  try {
    if (!view.heard) {
      // What it is set to is read before it takes part, so that settings
      // that make no sense are said now, and not when somebody asks it.
      // Who may ask it beside people is said to what reads its seats only where any is: set as before, it reads
      // them as it did.
      var askers = about.askers || [];
      var setting = { seats: about.seats, mode: about.mode, outcome: about.outcome, needed: about.needed };
      // Talking it over, asked or always, takes two agents at least, as `discuss` does (version 10).
      if (about.discussion === "asked" || about.discussion === "always") setting.mode = "discuss";
      if (askers.length) setting.askers = askers;
      // What `blind` says is read first: a word it does not know is said before anything is made.
      var blind = blindOf(about.blind);
      if (!blind) {
        s.decided.push({ key: "failed-for", do: "fail", with: { message: "`blind` is `yes`, `no`, or empty for its usual (blind where every seat can be kept apart); `" + about.blind + "` is none of them" } });
        throw WAIT;
      }
      var refuse = function (message) {
        s.decided.push({ key: "failed-for", do: "fail", with: { message: message } });
        throw WAIT;
      };
      if (captainNamed(about.reporter) === null) refuse("`reporter` is `bot`, or `agent:<name>` for a captain; `" + about.reporter + "` is neither");
      if (PICKS.indexOf(or(about.pick, "random")) < 0) refuse("`pick` is `random`, `first`, `turn`, `least` or `rank`; `" + about.pick + "` is none of them");
      if (SEES.indexOf(or(about.captain_sees, "named")) < 0) refuse("`captain_sees` is `named` or `numbered`; `" + about.captain_sees + "` is neither");
      if (REPORTS.indexOf(or(about.report, "reasons")) < 0) refuse("`report` is `reasons` or `count`; `" + about.report + "` is neither");
      if (DISCUSSIONS.indexOf(or(about.discussion, "")) < 0) {
        s.decided.push({ key: "failed-for", do: "fail", with: { message: "`discussion` is `none`, `asked` or `always`, or empty for what `mode` says; `" + about.discussion + "` is none of them" } });
        throw WAIT;
      }
      if (MEMORIES.indexOf(or(about.memory, "own")) < 0) {
        s.decided.push({ key: "failed-for", do: "fail", with: { message: "`memory` is `own`, `fresh` or `all`; `" + about.memory + "` is none of them" } });
        throw WAIT;
      }
      if (!String(or(about.procedure, "std/council-session")).trim()) {
        s.decided.push({ key: "failed-for", do: "fail", with: { message: "`procedure` names the blueprint each session runs, such as `std/council-session`" } });
        throw WAIT;
      }
      var seats = s.need("seats", "council.seated", setting);
      var channel = s.need("channel", "channel.ensure", { name: about.channel });
      var join = s.need("join", "channel.join", { channel: channel.id, name: about.name, kind: "council" });
      var project = channel.project || (view.instance || {}).project || "";
      var room = s.need("room", "channel.ensure", roomOf(channel, join.called, project));
      // Applied, its sessions and ballots are kept private (version 7).
      var tables = project ? privately(s, project, join.called) : null;
      // Its sessions run its procedure, handed its memory and a score's bar (version 9).
      var remembered = { channel: channel.id, called: join.called, seats: seats.seats, tables: tables, room: { id: room.id, name: room.name }, ballots: true,
        procedured: true };
      if (askers.length || kept.askers) remembered.askers = seats.askers || [];
      // Blind where it is set so, or where its usual and every seat can be kept apart (version 8).
      if (blind !== "no") {
        var not = apart(s, about, seats.seats || [], project, channel.name);
        if (not && blind === "yes") {
          s.decided.push({ key: "failed-for", do: "fail", with: { message: "@" + join.called + " is blind, each seat answering in a channel kept to it, and " + not.why } });
          throw WAIT;
        }
        if (!not) remembered.blind = true;
        else if (not.because) remembered.open_because = not.because;
      }
      // What it kept is set, so a council set blind and then open, or open for a reason it no longer has, forgets it.
      if (!remembered.blind && kept.blind) remembered.blind = false;
      if (!remembered.open_because && kept.open_because) remembered.open_because = "";
      s.need("remember", "set", remembered);
      return { end: "on" };
    }
    // As the daemon starts: what it kept in tables of its own before, carried into its project's tables of councils.
    if (view.heard.topic === "system.started") {
      var had = kept.tables || null;
      if (!had || current(had) || !had.project) return { end: "on" };
      var now = declared(s, "", had.project, kept.called, had);
      if (now !== had) s.need("tables", "set", { tables: now });
      return { end: "on" };
    }
    var data = view.heard.data || {};
    // Only where it is, only when it is named, and only by a person or an agent it lists among its askers (none
    // sits on it): what its seats say in its thread never asks it again.
    var named = (data.mentions || []).indexOf(kept.called) >= 0;
    var listed = data.author_kind === "agent" && (kept.askers || []).indexOf(data.author) >= 0;
    // Said for a person under a grant that names it alone, by an agent that does not sit on it (version 5).
    var vouched = data.author_kind === "agent" && typeof data["for"] === "string" && data.naming === kept.called &&
      !(kept.seats || []).some(function (seat) { return seat.kind === "agent" && "agent:" + seat.who === data.author; });
    if (data.channel !== kept.channel || !named) return { end: "on" };
    if (data.author_kind !== "user" && !listed && !vouched) {
      // An agent that sits on it says its name in its sessions, which asks nothing; a bot is not answered; and what an
      // agent says for a person under a grant is held to what the grant names (version 5), and told nothing more here.
      var sits = (kept.seats || []).some(function (seat) { return seat.kind === "agent" && "agent:" + seat.who === data.author; });
      if (data.author_kind !== "agent" || sits || typeof data["for"] === "string") return { end: "on" };
      s.decided.push({ key: "unasked", do: "channel.post", with: { channel: data.channel, thread: data.thread || data.id, as: kept.called,
        kind: "council", body: unasked(kept, data.author_name || data.author) } });
      var said = s.find("unasked");
      if (!said || said.status === "in hand") throw WAIT;
      return { end: "on" };
    }
    // Applied before it kept tables, it declares them now, where its channel is a project's; and what it kept in
    // tables of its own before is carried into its project's tables of councils, where no session of it is under way.
    var tables = kept.tables || null;
    var project = tables && tables.project ? tables.project : data.project;
    if (!current(tables) && project) {
      var now = declared(s, "", project, kept.called, tables);
      if (now !== tables) s.need("tables", "set", { tables: now });
      tables = now;
    }
    var procedure = kept.procedured ? String(or(about.procedure, "")).trim() || "std/council-session" : "std/council-session";
    var session = {
      blueprint: procedure,
      as: "council-" + kept.called + "-" + data.id,
      with: {
        channel: data.channel,
        channel_name: data.channel_name,
        // Asked in a thread, it is held in that thread.
        root: data.thread || data.id,
        asked: data.body,
        asker: vouched ? data["for"] : data.author,
        asker_name: vouched ? data.for_name + " · through " + data.author_name : data.author_name,
        council: kept.called,
        seats: kept.seats,
        mode: about.mode,
        outcome: about.outcome,
        needed: about.needed,
        yes: about.yes,
        no: about.no,
        scale: about.scale,
        turns: about.turns,
        within: about.within,
        waits: about.waits,
        project: tables ? tables.project : "",
        sessions: tables ? tables.sessions : "",
        seats_table: tables ? tables.seats : "",
        // Kept from version 6: a council kept with none asks its seats in the asking thread, as before.
        room: kept.room ? kept.room.id : "",
        room_name: kept.room ? kept.room.name : "",
      },
    };
    // Kept from version 7: its seats' answers are ballots.
    if (kept.ballots) session.with.ballots = true;
    // Kept from version 8: each agent that sits answers in a channel of its own.
    if (kept.blind) session.with.blind = true;
    // Kept from version 9: what a seat is handed of the round before, and a score's bar, said where set.
    // How it talks it over, where it says (version 10): a council that says nothing hands nothing, as before.
    if (about.discussion) session.with.discussion = about.discussion;
    // Its captain and what its report says, where said otherwise than their usual (version 11).
    if (captainNamed(about.reporter)) session.with.reporter = about.reporter;
    if (captainNamed(about.reporter) && about.captain_sees === "numbered") session.with.captain_sees = "numbered";
    if (about.report === "count") session.with.report = "count";
    // Its captain's words kept with the session, where its sessions table has the room for them (version 13).
    if (captainNamed(about.reporter) && tables && tables.captains) session.with.captain_kept = true;
    // How its seats of a role or a list are drawn (version 12), where it has any.
    if ((kept.seats || []).some(function (seat) { return seat.kind === "role" || seat.kind === "among"; })) session.with.pick = or(about.pick, "random");
    if (kept.procedured) {
      session.with.memory = or(about.memory, "own");
      if (about.pass > 0) session.with.pass = about.pass;
      if (about.least > 0) session.with.least = about.least;
    }
    s.decided.push({ key: "session", do: "start", with: session });
    var started = s.find("session");
    if (!started || started.status === "in hand") throw WAIT;
    // A procedure that could not be started is said where it was asked, so that whoever asked is not left waiting.
    if (started.status === "failed") {
      s.need("unstarted", "channel.post", { channel: data.channel, thread: data.thread || data.id, as: kept.called, kind: "council",
        body: "@" + kept.called + " could not hold a session: its procedure `" + procedure + "` could not be started: " + or(started.why, "") +
          ". Load it (`mw blueprint load`), or set its `procedure` to one that is there." });
    }
    return { end: "on" };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
