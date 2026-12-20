// std/council-session: one asking of a council (`std/council`), held in the
// thread of the message that asked it. The council says in the thread who
// is asked; in `discuss`, its agents talk it over there first, a turn at a
// time (`discussion.next`), until they agree or have had as many turns as
// it allows; then each seat answers for itself, all at once. What they come
// to is counted (`council.tally`), said in the thread by the council, and
// told to whoever asked, in their inbox, the line opening the thread.
//
// An agent's seat is a turn of that agent asked in the thread, which it
// answers there as itself, in its project's folder as any turn of it in
// the channel is. A person's seat is told in their inbox, the line opening
// the thread, and is what they next say there, waited for as long as the
// council says (`waits`). A bot's seat is what its command prints, run
// with what was asked in its environment and never in the command. The
// word a person or a command chose is read from its words by the tally. Each seat is asked by a word of its own
// (`<root>:seat-<n>`), so one in hand as the daemon stops is found again
// and nobody is asked twice; what a seat answered is kept with its step.
//
// Where its council keeps tables (`sessions`, `seats_table`, version 2; the
// project's tables of every council's from version 3, each row saying its
// council, and its rounds counted among its council's alone), the
// session is a row of the first as it begins (what was asked, by whom, what
// it is about as `council.about` reads it, and which round of that it is:
// the sessions about the same thing before it, in the order they were made,
// counted once its own row is there, so two asked at once are two rounds)
// and is written what it came to as it ends, with what changed since the
// round before; each seat's answer is a row of the second. Each row is one
// step, written with the event that says it, so a session taken up after a
// stop writes none twice; a table taken away keeps no row, and the session
// goes on.
//
// Version 4 (card 1076, P1 of `docs/design/councils.md`): handed its
// council's **room** (`room`, `room_name`; `std/council` 6), it asks no seat
// in the asking thread, which then holds only what the council says: who it
// asks, and what they came to with each seat's word. Each agent seat is
// handed a ballot, a message the channel's bot says in the room, and asked
// in that ballot's thread, where it answers as itself; a person's seat is
// told of their ballot in their inbox and answers in its thread; in
// `discuss` the agents talk it over in a thread of the room and answer
// there. Handed no room (a council of 5 or before, or a session begun under
// 3), it asks in the asking thread, as 3 did.
//
// Version 5 (card 1076, P2): handed `ballots` (`std/council` 7), each
// seat's answer is a **ballot**. Where its council keeps tables (the
// project's Council sessions and Ballots, kept to whoever holds
// `private:councils`), a seat's ballot is a row of Ballots written before
// the seat is asked (the session, the seat, which question, the format,
// the deadline, what it is handed, and the seat's word the round before),
// and is written what the seat came to as the session ends. An agent's
// answer that does not end with a word its format offers is asked once
// more, in the same thread, saying what fits (asked by `<root>:seat-<n>:
// again`); a second miss is no answer. And the session ends saying what
// they came to and its figures, never their words, which the asking
// thread and its ballots hold. Handed none, it does as 4 did.
//
// Version 6 (card 1076, P3): handed `blind` (`std/council` 8), each agent
// seat answers in a channel of its own: its **seat channel**, a channel of
// the council's project kept to its members (`@review in #shop · ann`, one
// per council and agent), made or found again as the seat is handed its
// ballot, with whoever applied the council in it and the agent brought in to
// answer there only (`channel.bring`). Its ballot is said there by the
// project's conductor, and it is asked in that ballot's thread, so its turn,
// its answer, the re-ask of a miss and every event of them are that
// channel's, read by its members alone: no seat reads another's. The asking
// thread says each answers in a channel of its own; the room holds nothing.
// Handed none, it does as 5 did.
//
// Version 7 (card 1076, P4): its **questions** (`questions`; one, in its
// council's format, where none is said), each a format of its own (the
// council's, where it says none) and what each of its outcomes leads to
// (`leads`: the number of the question asked next; any other ends the
// session with it). Each question hands every seat a ballot, written with
// the format it was handed and which question it is, and is counted; the
// asking thread is told each question's count, and the session ends with the
// last's. A score may say a pass mark (`pass`) and how many scores it takes
// (`least`). And a seat is handed what its `memory` says of the round before
// about the same thing: nothing (`fresh`, or none said, as 6), its own word
// and reason (`own`), or every seat's reasons, named by nobody (`all`).
// A procedure of one's own (`std/council` 9's `procedure`) may call this
// with questions of its own: `examples/councils/two-questions.js`.
//
// Version 8 (card 1076, P5): its **discussion** (`discussion`, and a
// question's own): `none`, each seat answers alone; `always`, its agents talk
// it over in a thread of the room first, a turn at a time, as `discuss` did;
// `asked`, a first question, a verdict of `talk` or `alone` with its ballots,
// asks each seat whether to, and more than half saying `talk`, they do. A
// question after the first talks it over under keys of its own (`q2-talk`,
// `q2-turn-1`). Blind, the talk is in the room too, read by whoever reads
// channels, and each seat's vote after it is a ballot in its own channel
// carrying what each turn said there. Handed none, it reads `mode` as 7 did.
//
// Version 9 (card 1076, P6): handed a **captain** (`reporter`, `agent:<name>`;
// `parts/council-session-captain.js`), it asks that agent once its last
// question has closed, handing it every ballot of the session by seat name
// (or by number, `captain_sees = numbered`), in a thread of the room or, blind,
// in a channel kept to it; what it writes is said under the count, marked as
// its own, and a captain that fails leaves the count with one line of why.
// `report = count` leaves the seats' reasons out of what the asking thread is
// told. Handed none of these, it reports as 8 did.
//
// Version 10 (card 1076, P7): a seat of a role (`role:<word>`) or a list
// (`among:<name> …`) is drawn as the session begins, before any question
// (`agent.draw`, a step, so a stop after it draws nothing again; `pick`), never
// an agent of another seat nor its captain, and blind, never one that may be in
// no kept channel. A seat with nobody left to draw has not answered, at once,
// saying why. Every question, the talk and the captain's view are of the
// agents drawn. A session of named seats alone draws nothing, as 9.
//
// Version 12 (card 1334): a seat is handed what its `memory` says of the round
// before for every question, each of that question's ballots of the round
// before (11 handed the first question's alone), and each ballot's word the
// round before is of its own question. Blind and talked over first, each
// seat's vote carries the room's thread as it stood once the talk ended, read
// whole (`channel.thread`), so that what a person said there is carried with
// what the seats said; 11 carried the talk turns' replies alone. And handed
// `captain_kept` (`std/council` 13), what its captain wrote, or why it wrote
// nothing, is written on its session's row (`captain`, `captain_said`).

var meta = {
  name: "std/council-session",
  version: 12,
  description: "One asking of a council, held in a thread: its seats talk it over or answer each for itself, and what they come to is counted and told.",
  takes: [
    { name: "channel", label: "Channel", kind: "text", says: "The channel's id." },
    { name: "channel_name", label: "Channel name", kind: "text", says: "What it is called." },
    { name: "root", label: "Root message", kind: "text", says: "The message whose thread it is held in." },
    { name: "asked", label: "Question", kind: "text", says: "What the council was asked." },
    { name: "asker", label: "Asker", kind: "text", says: "Who asked it, as an actor." },
    { name: "asker_name", label: "Asker name", kind: "text", default: "", says: "Who asked it, by name." },
    { name: "council", label: "Council", kind: "text", says: "What the council is called." },
    { name: "seats", label: "Who sits on it", kind: "list", says: "Its seats, each its `kind` and `who`, as `council.seated` read them: an agent, a role or a list to draw from, a person or a bot." },
    { name: "pick", label: "How a drawn seat is chosen", choices: ["random", "first", "turn", "least", "rank"], kind: "text", default: "random", says: "How a seat of a role or a list is drawn among those left: `random`, `first`, `turn`, `least` or `rank`." },
    { name: "mode", label: "How they answer", choices: ["independent", "discuss"], kind: "text", default: "independent", says: "`independent` or `discuss`." },
    { name: "outcome", label: "What it comes to", choices: ["verdict", "score", "summary"], kind: "text", default: "verdict", says: "`verdict`, `score` or `summary`." },
    { name: "needed", label: "How many must approve", kind: "number", default: 0, says: "Of a verdict: how many have to approve." },
    { name: "yes", label: "The word for approving", kind: "text", default: "approve", says: "Of a verdict: the word for it." },
    { name: "no", label: "The word for rejecting", kind: "text", default: "reject", says: "Of a verdict: the word against it." },
    { name: "scale", label: "The highest score", kind: "number", default: 10, says: "Of a score: the highest there is." },
    { name: "turns", label: "How many turns they talk it over", kind: "number", default: 6, says: "In `discuss`: how many turns at most." },
    { name: "within", label: "How long each has to answer", kind: "text", default: "", says: "How long an agent's seat may take." },
    { name: "waits", label: "How long a person is waited for", kind: "text", default: "1d", says: "How long a person's seat, or an external agent's, is waited for." },
    { name: "project", label: "Project", kind: "text", default: "", says: "The project its council's tables are in." },
    { name: "sessions", label: "Sessions", kind: "text", default: "", says: "Its council's table of sessions, where it keeps one: this session is a row of it." },
    { name: "seats_table", label: "Seats table", kind: "text", default: "", says: "Its council's table of its seats' answers: each seat's answer is a row of it." },
    { name: "room", label: "Room", kind: "text", default: "", says: "Its council's room, by its id: where each seat is handed its ballot and answers. None: in the asking thread." },
    { name: "room_name", label: "Room name", kind: "text", default: "", says: "What its council's room is called." },
    {
      name: "ballots", label: "Ballots", kind: "flag", default: false,
      says: "Whether each seat's answer is a ballot: a row of its council's ballots written before it is asked, an agent's answer that does not fit asked once more, and the session ending with what they came to and not their words.",
    },
    {
      name: "blind", label: "Use a private channel for each seat", kind: "flag", default: false,
      says: "Whether each agent seat answers in a channel of its own, kept to it and whoever applied the council, where no other seat reads it.",
    },
    { name: "pass", label: "The least mean score that passes", kind: "number", default: 0, says: "Of a score: the least mean that passes it. None, if 0." },
    { name: "least", label: "How many scores it takes", kind: "number", default: 0, says: "Of a score: how many scores it takes; more than half of the seats where `pass` is said, if 0." },
    { name: "memory", label: "What a seat is handed of the round before", choices: ["", "own", "fresh", "all"], kind: "text", default: "", says: "What a seat is handed of the round before about the same thing: `fresh` (or empty), nothing; `own`, its own word and reason; `all`, every seat's reasons, named by nobody." },
    { name: "discussion", label: "Whether they talk it over", choices: ["", "none", "asked", "always"], kind: "text", default: "", says: "`none`, each seat answers alone; `asked`, each is asked first whether to talk it over, and more than half saying so, they do; `always`, its agents talk it over first. As `mode` says, if empty." },
    { name: "reporter", label: "Who reports", kind: "text", default: "bot", says: "Who words its report: `bot`, the council's count alone; or `agent:<name>`, a captain, asked once the last question has closed and handed every ballot, whose words are said under the count." },
    { name: "captain_sees", label: "How the captain is handed the ballots", choices: ["named", "numbered"], kind: "text", default: "named", says: "How its captain is handed the ballots: `named`, each by its seat's name; `numbered`, by its number." },
    { name: "captain_kept", label: "Captain kept", kind: "flag", default: false, says: "Whether its council's sessions table keeps what its captain writes: who (`captain`) and its words or why there are none (`captain_said`), on its session's row." },
    { name: "report", label: "What the asking thread is told", choices: ["reasons", "count"], kind: "text", default: "reasons", says: "What the asking thread is told: `reasons`, each seat's word and why; `count`, each seat's word alone." },
    {
      name: "questions", label: "Questions", kind: "list", default: [],
      says: "Its questions, in order, each `words`, its `discussion`, a format (`outcome`, `yes`, `no`, `needed`, `scale`, `pass`, `least`; the session's where it says none) and `leads`, what each of its outcomes leads to (`{ \"passed\": 2 }`: question 2 next; any other ends it). One in the session's format, if empty.",
    },
  ],
  does: ["channel.post", "discussion.next", "text.put", "agent.task", "shell", "council.tally", "inbox.tell",
    "council.about", "record.add", "record.update", "record.get", "rows.read", "channel.ensure", "channel.bring", "agent.draw",
    "channel.thread"],
  ends: ["done"],
  // Its cases are in `cases/council-session.js`, put before this text as it ships (`behaviours::SCRIPTS`).
  cases: cases(),
};

var WAIT = {};

function Steps(view) {
  this.done = {};
  var done = this.done;
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  this.decided = [];
}
// Decides `key`, and gives what it came to once it has settled (ended or failed).
Steps.prototype.decide = function (key, does, given) {
  // Decided once an answer: what two questions ask of one step (a seat's channel) is one step.
  this.pushed = this.pushed || {};
  if (!this.pushed[key]) this.decided.push({ key: key, do: does, with: given || {} });
  this.pushed[key] = true;
  var one = this.done[key];
  return one && one.status !== "in hand" ? one : null;
};
// The same, for what it cannot go on without: what it gave once it has ended.
Steps.prototype.need = function (key, does, given) {
  var one = this.decide(key, does, given);
  if (!one) throw WAIT;
  if (one.status === "failed") {
    this.decided.push({ key: key + "-failed", do: "fail", with: { message: "step `" + key + "` failed: " + (one.why || "") } });
    throw WAIT;
  }
  return one.output || {};
};

function or(value, otherwise) {
  return value === undefined || value === null ? otherwise : value;
}

function named(seat) {
  if (seat.kind === "none") return "nobody (" + seat.why + ")";
  return seat.kind === "agent" ? seat.who : seat.kind === "person" ? "@" + seat.who : "`" + seat.who + "`";
}

// Who sits in each seat (version 10): where any is of a role or a list, drawn once as the session begins, never its
// captain; the session as it was handed otherwise. A step of its own, so a stop after it draws nothing again.
function drawnFor(s, about) {
  var seats = about.seats || [];
  if (!seats.some(function (seat) { return seat.kind === "role" || seat.kind === "among"; })) return about;
  var captain = captainOf(about);
  // An external agent is drawn as any is (version 11): its ballot waits in its box for it to answer.
  var drew = s.need("draw", "agent.draw", { seats: seats, pick: or(about.pick, "random"), not: captain ? [captain] : [],
    blind: blindly(about), project: or(about.project, ""), external: true });
  var sat = {};
  for (var name in about) sat[name] = about[name];
  sat.seats = drew.seats || seats;
  return sat;
}

function listed(names) {
  if (names.length < 2) return names.join("");
  return names.slice(0, -1).join(", ") + " and " + names[names.length - 1];
}

// What a seat may end with: of a verdict its two words, of a score each
// number up to the scale, of a summary nothing.
function options(about) {
  if (about.outcome === "verdict") return [about.yes, about.no];
  if (about.outcome !== "score") return [];
  var all = [];
  for (var n = 0; n <= or(about.scale, 10); n++) all.push(String(n));
  return all;
}

// How it talks it over (`discussed`, `discussionOf`, `whether`) is in `parts/council-session-talk.js`, and its
// captain (`captained`) in `parts/council-session-captain.js`, each put after this text as it ships
// (`behaviours::SCRIPTS`).

// What a question's count says in the asking thread: whether they chose to talk it over, where they were asked, then
// its count; the seats' words alone where its report is the count (`bare`).
function counted(one, bare) {
  var chose = one.chose ? "Talk it over first: " + counts(one.chose.said, one.chose.tally, bare) + "\n\n" : "";
  return chose + counts(one.said, one.tally, bare);
}

// What was asked, quoted in the room, with no `@` in it read as naming anybody there: a ballot is the bot's, and what
// it names would be asked.
function quoted(asked) {
  return String(or(asked, "")).split("\n").map(function (line) { return "> " + line.replace(/@/g, "@\u200b"); }).join("\n");
}

// What a seat is asked to come to, as its ballot says it.
function asking(about) {
  if (about._whether) return "whether to talk it over first (talk or alone)";
  if (about.outcome === "verdict") return "a verdict (" + about.yes + " or " + about.no + ")";
  if (about.outcome === "score") return "a score from 0 to " + or(about.scale, 10) + (about.pass > 0 ? " (" + about.pass + " to pass)" : "");
  return "what they make of it";
}

// A seat's ballot, said in the room by the channel's bot (version 4), or in its seat channel by the project's
// conductor (version 6, `into`): the `n`th of the session's, and its thread is where the seat answers.
function ballot(s, about, seat, n, into) {
  var of = (about.seats || []).length;
  // Of a session of more than one question (version 7), which it is, and its words.
  var which = about._of > 1 ? " (question " + about._nth + " of " + about._of + ")" : "";
  var words = about._words ? "\n\n" + quoted(about._words) : "";
  // Blind, after the room talked it over (version 8): what was said there, as it stood, since this thread remembers
  // nothing of the room.
  var talk = about._talk && about._talk.length ? "\n\nWhat the seats said in #" + about.room_name + " before this vote:\n" + quoted(about._talk.join("\n")) : "";
  return s.decide(or(about._pre, "") + "ballot-" + n, "channel.post", { channel: into,
    body: "Ballot " + n + " of " + of + which + ", for " + seat.who + ": what " + about.council + " in #" + about.channel_name + " was asked by " +
      about.asker_name + ", " + asking(about) + ".\n\n" + quoted(about.asked) + words + talk });
}

// Whether the session is blind (version 6): each agent seat in a channel of its own. Talked over first (version 8),
// the talk is in the room, and each seat's vote after it a ballot in its own channel that carries what was said.
function blindly(about) {
  return !!about.blind;
}

// An agent seat's channel (version 6): kept to whoever applied the council and the agent, one per council and agent,
// found again by its name; the agent brought in to answer there. Its id; `{ why }` where it could not be made or the
// agent brought in; nothing while either is under way.
function seatChannel(s, about, seat, n) {
  var made = s.decide("seat-channel-" + n, "channel.ensure", {
    name: "@" + about.council + " in #" + about.channel_name + " · " + seat.who, project: about.project, kept: true,
    topic: "Where " + seat.who + " answers the ballots of @" + about.council + " in #" + about.channel_name + ", kept to it and whoever applied the council.",
  });
  if (!made) return null;
  if (made.status === "failed") return { why: "its channel could not be made: " + or(made.why, "") };
  var id = (made.output || {}).id;
  var brought = s.decide("seat-in-" + n, "channel.bring", { channel: id, agent: seat.who });
  if (!brought) return null;
  if (brought.status === "failed") return { why: "it could not be brought into its channel: " + or(brought.why, "") };
  return id;
}

// How a person answers, as they are told it: what their answer begins with.
function answering(about) {
  if (about.outcome === "verdict") return "Answer in its thread, beginning with `" + about.yes + "` or `" + about.no + "`.";
  if (about.outcome === "score") return "Answer in its thread, beginning with a score from 0 to " + or(about.scale, 10) + ".";
  return "Answer in its thread with what you make of it.";
}

// A person's seat: told in their inbox, the line opening the thread, and
// their answer what they next say in it, waited for as long as the
// council says. What they said is their seat's whole answer.
function person(s, about, seat, key, place) {
  var told = s.decide(key + "-told", "inbox.tell", {
    to: "@" + seat.who,
    says: "@" + about.council + " in #" + about.channel_name + " asks you as one of its seats: " + about.asked + " " + answering(about) +
      (about.room ? " Your ballot is in #" + about.room_name + "." : ""),
    why: "seat",
    about: about.root,
    once: key,
    parts: [{ kind: "message", channel: place.channel, message: place.message }],
  });
  // Not told yet, its seat is not yet waited for; not told at all, it could not be asked.
  if (!told) return null;
  if (told.status === "failed") return told;
  var who = ((told.output || {}).told || [])[0];
  if (!who) return { status: "failed", why: "@" + seat.who + " has no inbox to be asked in" };
  return s.decide(key, "wait", {
    event: "channel.message",
    scope: "fleet",
    where: "event.data.thread == '" + place.thread + "' && event.data.author == '" + who + "'",
    timeout: or(about.waits, "1d"),
  });
}

// A bot's seat: its command, run with what was asked, and what it printed.
function bot(s, about, seat, key) {
  return s.decide(key, "shell", {
    run: seat.who,
    env: { ASKED: about.asked, ASKER: about.asker_name, CHANNEL: about.channel_name, COUNCIL: about.council },
  });
}

// What each seat said, in the order of the seats, once all have; a seat
// that could not answer said nothing, in the words of why. With ballots
// (version 5) kept as rows (`kept`, the session's row; `before`, each
// seat's word the round before), each seat's row is written before it is
// asked, and an agent's answer that does not fit is asked once more.
function seated(s, about, prompt, opened, talked, kept, before) {
  var all = true;
  var said = [];
  (about.seats || []).forEach(function (seat, at) {
    var key = or(about._pre, "") + "seat-" + (at + 1);
    var one = null;
    // Nobody was left to draw for it (version 10): it has not answered, at once, and nothing is handed.
    if (seat.kind === "none") {
      said.push({ by: "nobody", decision: "", words: "could not answer: " + or(seat.why, "nobody was drawn"), answered: false });
      return;
    }
    if (about.ballots && kept && about.seats_table && !balloted(s, about, kept, beforeOf(before, about), seat, at + 1)) {
      all = false;
      return;
    }
    // Where it is asked: in the asking thread (before version 4); the room's thread it was talked over in; or the
    // thread of a ballot of its own in the room.
    var place = talked || { channel: about.channel, thread: about.root, message: opened.id };
    // Blind (version 6), an agent's ballot is handed in its seat channel, made and the agent brought in first.
    var into = about.room;
    if (blindly(about) && seat.kind === "agent") {
      into = seatChannel(s, about, seat, at + 1);
      if (!into) {
        all = false;
        return;
      }
      if (into.why) {
        said.push({ by: seat.who, decision: "", words: "could not answer: " + into.why, answered: false });
        return;
      }
    }
    if (into && seat.kind !== "bot" && !(talked && seat.kind === "agent")) {
      var handed = ballot(s, about, seat, at + 1, into);
      if (!handed) {
        all = false;
        return;
      }
      if (handed.status === "failed") {
        said.push({ by: seat.kind === "person" ? "@" + seat.who : seat.who, decision: "", words: "could not answer: its ballot could not be handed: " + or(handed.why, ""), answered: false });
        return;
      }
      var id = (handed.output || {}).id;
      place = { channel: into, thread: id, message: id };
    }
    if (seat.kind === "agent") {
      // What its memory hands it of the round before, beside what every seat is asked (version 7).
      var note = remembered(s, about, seat, at + 1);
      if (note === null) {
        all = false;
        return;
      }
      one = s.decide(key, "agent.task", {
        slot: seat.who, channel: place.channel, thread: "thread:" + place.thread, prompt: note ? prompt + "\n\n" + note : prompt,
        options: options(about), asking: about.root + ":" + key, within: or(about.within, ""),
        // An external agent may sit (version 11), waited for as a person is.
        external: true, waits: or(about.waits, "1d"),
      });
      if (one && about.ballots) one = again(s, about, one, key, place, seat);
    } else {
      one = seat.kind === "person" ? person(s, about, seat, key, place) : bot(s, about, seat, key);
    }
    if (!one) {
      all = false;
      return;
    }
    if (seat.kind !== "agent") {
      said.push(other(seat, one, about));
      return;
    }
    var out = one.output || {};
    if (one.status === "failed" || out.available === false || out.cut) {
      var why = one.status === "failed" ? or(one.why, "") : out.cut ? "its time ran out" : "it was not there to ask";
      said.push({ by: seat.who, decision: "", words: "could not answer: " + why, answered: false, again: !!one.again });
      return;
    }
    // Its own figures stay with its answer: what its turn cost and took, and what it ran on.
    var answer = { by: or(out.slot, seat.who), decision: or(out.decision, ""), words: or(out.reply, ""),
      cost_usd: or(out.cost_usd, null), took_ms: or(out.duration_ms, null) };
    if (about.ballots) {
      answer.again = !!one.again;
      answer.program = or(out.program, "");
      answer.model = or(out.model, "");
    }
    said.push(answer);
  });
  if (!all) throw WAIT;
  return said;
}

// What a seat's ballot hands it, as its row says: the format it is asked to answer in.
function format(about) {
  if (about.outcome === "verdict") return "verdict: " + about.yes + " or " + about.no;
  if (about.outcome === "score") {
    return "score: 0 to " + or(about.scale, 10) + (about.pass > 0 ? ", passing at " + about.pass : "") +
      (about.least > 0 ? ", " + about.least + " scores needed" : "");
  }
  return "summary";
}

// A seat's ballot as a row of its council's ballots (version 5), written before it is asked: the settled step, or
// nothing while it is written. A row that could not be written is gone without, and the seat is asked all the same.
function balloted(s, about, kept, before, seat, n) {
  var by = seat.kind === "person" ? "@" + seat.who : seat.who;
  return s.decide(or(about._pre, "") + "ballot-row-" + n, "record.add", { project: about.project, collection: about.seats_table, fields: {
    title: by, council: about.council, session: kept.id, seat: n, question: or(about._nth, 1), kind: KINDS[seat.kind] || seat.kind || "",
    round: kept.round, about: kept.about, format: format(about), handed: about._words ? about.asked + "\n\n" + about._words : about.asked,
    within: seat.kind === "person" ? or(about.waits, "1d") : seat.kind === "agent" ? or(about.within, "") : "",
    word_before: kept.before ? or(before[by], "") : "", status: "handed",
  } });
}

// The words a ballot counts, said as a seat is asked again.
function fits(about) {
  if (about.outcome === "verdict") return "`" + about.yes + "` or `" + about.no + "`";
  return "a whole number from 0 to " + or(about.scale, 10);
}

// An agent's answer that ends with no word its format offers, asked once more in the same thread (version 5): what
// came of it, or nothing while it is asked. Twice so, it has not answered. A turn that failed, was cut by its time or
// found nobody is no miss, and is not asked again.
function again(s, about, one, key, place, seat) {
  var offered = options(about);
  var out = one.output || {};
  var fit = function (said) { return offered.indexOf(or(said.decision, "")) >= 0; };
  if (one.status !== "ended" || !offered.length || out.available === false || out.cut || fit(out)) return one;
  var asks = s.decide(key + "-again-asks", "text.put", { parts: [{ from: "council/again.md", with: { fits: fits(about) } }] });
  if (!asks) return null;
  if (asks.status === "failed") return { status: "failed", why: "it did not end with " + fits(about) + ", and could not be asked again", again: true };
  var second = s.decide(key + "-again", "agent.task", {
    slot: or(out.slot, seat.who), channel: place.channel, thread: "thread:" + place.thread, prompt: (asks.output || {}).text,
    options: offered, asking: about.root + ":" + key + ":again", within: or(about.within, ""),
    external: true, waits: or(about.waits, "1d"),
  });
  if (!second) return null;
  var then = second.output || {};
  if (second.status === "ended" && then.available !== false && !then.cut && !fit(then)) {
    return { status: "failed", why: "twice it did not end with " + fits(about), again: true };
  }
  // Both turns' cost is the seat's.
  var both = {};
  for (var name in then) both[name] = then[name];
  if (typeof out.cost_usd === "number") both.cost_usd = out.cost_usd + (typeof then.cost_usd === "number" ? then.cost_usd : 0);
  return { status: second.status, why: second.why, output: both, again: true };
}

// What a person or a command said, as a seat's answer: the word it is
// counted by is read from its words (`reads`), by the tally.
function other(seat, one, about) {
  var by = seat.kind === "person" ? "@" + seat.who : seat.who;
  var out = one.output || {};
  if (one.status === "failed") return { by: by, decision: "", words: "could not answer: " + or(one.why, ""), answered: false };
  if (seat.kind === "person") {
    if (out.timed_out) return { by: by, decision: "", words: "did not answer in " + or(about.waits, "1d"), answered: false };
    return { by: by, decision: "", words: or(((out.event || {}).data || {}).body, ""), reads: true };
  }
  return { by: by, decision: "", words: or(out.stdout, "").trim(), reads: true };
}

// The project's tables of every council's sessions (version 3, `std/council`), and those kept to whoever holds
// `private:councils` (version 7).
var SHARED = "review-councils";
var KEPT = "council-sessions";

// What a row says, with its council where its council keeps its sessions in the project's tables of councils: a
// session begun in a council's own tables before (version 2) writes none, which those have not got.
function ofCouncil(fields, about) {
  if (about.sessions === SHARED || about.sessions === KEPT) fields.council = about.council;
  return fields;
}

// A seat's kind, as a row of the seats says it.
var KINDS = { agent: "agent", person: "person", bot: "command" };

// Its row of the sessions, where its council keeps them: written as it
// begins, with which round it is of what it is about. Nothing where it
// keeps none, or its row could not be written; it goes on either way.
function begun(s, about) {
  if (!about.sessions) return null;
  var asked = s.need("about", "council.about", { asked: about.asked, project: about.project });
  var row = s.decide("row", "record.add", { project: about.project, collection: about.sessions, fields: ofCouncil({
    title: about.asked.split("\n")[0].slice(0, 300), asked_by: about.asker, about: asked.about, outcome: "asking",
    counted_as: about.outcome, talked_over: about.mode === "discuss", seats: (about.seats || []).length,
    channel: about.channel, thread: about.root,
  }, about) });
  if (!row) throw WAIT;
  if (row.status !== "ended") return null;
  var kept = { id: (row.output || {}).id, about: asked.about, round: 1, before: null };
  if (!asked.about) return kept;
  // The sessions about the same thing, its own among them, in the order they were made: its round is where it stands.
  // Its council's alone, in a table every council of the project keeps its sessions in (version 3).
  var read = s.decide("rounds", "rows.read", { project: about.project, collection: about.sessions, saying: ofCouncil({ about: asked.about }, about) });
  if (!read) throw WAIT;
  var same = read.status === "ended" ? (read.output || {}).chosen || [] : [];
  var at = -1;
  for (var i = 0; i < same.length; i++) if (same[i].id === kept.id) at = i;
  if (at > 0) {
    kept.round = at + 1;
    kept.before = same[at - 1];
    if (!s.decide("round", "record.update", { id: kept.id, fields: { round: kept.round } })) throw WAIT;
  } else if (!s.decide("round", "record.update", { id: kept.id, fields: { round: 1 } })) {
    throw WAIT;
  }
  return kept;
}

// The format a whether-question's ballots are kept with (version 8): its rows are of the question they come before.
var WHETHER = "verdict: talk or alone";

// What each seat of the round before said, by who sat, read as this one's seats are asked or answer; and where
// `reasons` is handed, why, each by who sat. Each by its question (version 12; 11 read the first alone): its number,
// or `whether-` and the number of the question a whether-question came before.
function wordsBefore(s, about, kept, reasons) {
  var before = {};
  if (!kept || !kept.before || !about.seats_table) return before;
  var then = s.decide("before", "rows.read", { project: about.project, collection: about.seats_table, saying: { session: kept.before.id } });
  if (!then) throw WAIT;
  ((then.output || {}).chosen || []).forEach(function (one) {
    var key = (one.format === WHETHER ? "whether-" : "") + or(one.question, 1);
    before[key] = before[key] || {};
    before[key][one.title] = or(one.word, "");
    if (reasons && one.status !== "unanswered") {
      reasons[key] = reasons[key] || {};
      reasons[key][one.title] = or(one.reason, "");
    }
  });
  return before;
}

// Of what `wordsBefore` read, the question `about` asks: each seat's word or reason the round before, by who sat.
function beforeOf(read, about) {
  return (read || {})[(about._whether ? "whether-" : "") + or(about._nth, 1)] || {};
}

// What a seat's `memory` hands it of the round before about the same thing, of the question it is asked (version 12;
// the first alone in 11): its own word and reason (`own`), every seat's reasons named by nobody (`all`), or nothing;
// nothing while it is put together, and "" where there is nothing to hand. Never of a whether-question.
function remembered(s, about, seat, n) {
  var was = about._was;
  if (!was || about._whether || (about.memory !== "own" && about.memory !== "all")) return "";
  var pre = or(about._pre, "");
  var words = beforeOf(was.words, about);
  var reasons = beforeOf(was.reasons, about);
  var put = null;
  if (about.memory === "own") {
    if (reasons[seat.who] === undefined) return "";
    put = s.decide(pre + "seat-" + n + "-remembers", "text.put", { parts: [{ from: "council/before-own.md", with: {
      word: or(words[seat.who], "") || "nothing", reason: reasons[seat.who] || "(no reason given)", came: was.came || "nothing yet",
    } }] });
  } else {
    var all = Object.keys(reasons).map(function (who) { return reasons[who]; }).filter(function (one) { return one; });
    if (!all.length) return "";
    // In the order of their words, so that where each stands says nothing of who said it.
    all.sort();
    put = s.decide(pre + "remembers", "text.put", { parts: [{ from: "council/before-all.md", with: {
      reasons: all.map(function (one) { return "- " + one.split("\n").join("\n  "); }).join("\n"), came: was.came || "nothing yet",
    } }] });
  }
  if (!put) return null;
  return put.status === "ended" ? or((put.output || {}).text, "") : "";
}

// Each seat's answer a row of the seats, and the session's row written
// what it came to and what changed since the round before. Waits until
// each is written, or could not be. With ballots (version 5), each seat's
// row was written as it was handed, and is written what it came to.
function ended(s, about, kept, said, tally, before, last) {
  var words = (tally.decisions || []);
  var was = null;
  var pre = or(about._pre, "");
  before = beforeOf(about.ballots ? before : wordsBefore(s, about, kept), about);
  if (kept.before) {
    // Read as it is now: the round before may have been asking still as this one began.
    var row = s.decide("before-row", "record.get", { id: kept.before.id });
    if (!row) throw WAIT;
    was = row.status === "ended" ? or(((row.output || {}).data || {}).outcome, "") : or(kept.before.outcome, "");
  }
  var all = true;
  var changed = [];
  var cost = 0;
  said.forEach(function (one, at) {
    var word = or(words[at], one.decision);
    var seat = (about.seats || [])[at] || {};
    if (kept.before && before[one.by] !== undefined && before[one.by] !== word) changed.push(one.by + ": " + (before[one.by] || "nothing") + " → " + (word || "nothing"));
    if (typeof one.cost_usd === "number") cost += one.cost_usd;
    var seconds = typeof one.took_ms === "number" ? Math.round(one.took_ms / 1000) : null;
    if (about.ballots) {
      var handed = s.done[pre + "ballot-row-" + (at + 1)];
      var id = handed && handed.status === "ended" ? (handed.output || {}).id : "";
      if (!id) return;
      var answered = s.decide(pre + "ballot-answered-" + (at + 1), "record.update", { id: id, fields: {
        word: word, reason: one.words, status: one.answered === false ? "unanswered" : "answered", asked_again: !!one.again,
        program: or(one.program, ""), model: or(one.model, ""), cost: or(one.cost_usd, null), seconds: seconds,
      } });
      if (!answered) all = false;
      return;
    }
    // Rows of seats of before ballots are of the first question alone.
    if (pre) return;
    var added = s.decide("seat-row-" + (at + 1), "record.add", { project: about.project, collection: about.seats_table, fields: ofCouncil({
      title: one.by, session: kept.id, kind: KINDS[seat.kind] || seat.kind || "", round: kept.round, about: kept.about,
      word: word, word_before: kept.before ? or(before[one.by], "") : "", reason: one.words, answered: one.answered !== false,
      cost: or(one.cost_usd, null), seconds: seconds,
    }, about) });
    if (!added) all = false;
  });
  // Of a session of more than one question (version 7), its row is written once, as its last is counted, with
  // what every question cost (`last.cost`, the questions' before it).
  if (!last) {
    if (!all) throw WAIT;
    return cost;
  }
  cost += or(last.cost, 0);
  var outcome = or(tally.came, "");
  if (kept.before && was && was !== outcome) changed.unshift(was + " → " + outcome);
  var since = !kept.before ? "" : changed.length > 0 ? changed.join("; ") : "Nothing changed";
  var done = s.decide("row-ended", "record.update", { id: kept.id, fields: {
    outcome: outcome, came_to: last.says || tally.says, since_last_round: since, cost: cost > 0 ? Math.round(cost * 10000) / 10000 : null,
  } });
  if (!done || !all) throw WAIT;
  return cost;
}

// The session's questions (version 7): each its words, its format (the session's where it says none) and what each of
// its outcomes leads to; one in the session's format where none is said.
function questionsOf(about) {
  var said = Array.isArray(about.questions) ? about.questions.filter(function (one) { return one && typeof one === "object"; }) : [];
  if (!said.length) return [{ words: "", leads: {} }];
  return said.map(function (one) {
    return { words: or(one.words, ""), outcome: one.outcome, yes: one.yes, no: one.no, needed: one.needed, scale: one.scale,
      pass: one.pass, least: one.least, leads: one.leads || {}, discussion: one.discussion };
  });
}

// What the session is about as its `nth` question asks (version 7): its format over the session's, which step keys
// begin with (none for the first, so that a session of one question decides as 6 did), and its words.
function asQuestion(about, questions, nth) {
  var question = questions[nth - 1];
  var asked = {};
  for (var name in about) asked[name] = about[name];
  ["outcome", "yes", "no", "needed", "scale", "pass", "least"].forEach(function (name) {
    if (question[name] !== undefined && question[name] !== null) asked[name] = question[name];
  });
  asked._nth = nth;
  asked._of = questions.length;
  asked._pre = nth === 1 ? "" : "q" + nth + "-";
  asked._words = question.words;
  asked._leads = question.leads || {};
  return asked;
}

// What a question's count says in the asking thread: its sentence, then each seat's word and the first line of why;
// its word alone where its report is the count (`bare`, version 9).
function counts(said, tally, bare) {
  var lines = said.map(function (one, at) {
    var word = or((tally.decisions || [])[at], one.decision);
    return "- " + one.by + (word !== "" ? " (" + word + ")" : "") + (bare ? "" : ": " + one.words.split("\n")[0]);
  });
  return tally.says + "\n\n" + lines.join("\n");
}

function next(view) {
  var s = new Steps(view);
  var about = view.about || {};
  var seats = about.seats || [];
  try {
    // Who sits, drawn before anything is said (version 10).
    about = drawnFor(s, about);
    seats = about.seats || [];
    var talking = discussionOf(about, {});
    var how = talking === "always" ? "after talking it over" : talking === "asked" ? "after choosing whether to talk it over" : "each for itself";
    var opened = s.need("opened", "channel.post", {
      channel: about.channel, thread: about.root, as: about.council, kind: "council",
      body: "Asking " + seats.length + (seats.length === 1 ? " seat: " : " seats: ") + listed(seats.map(named)) + ", " + how +
        ", for a" + (about.outcome === "verdict" ? " verdict." : " " + about.outcome + ".") +
        (blindly(about) ? " Each answers in a channel of its own." : about.room ? " Each answers in #" + about.room_name + "." : ""),
    });
    var kept = begun(s, about);
    var agents = seats.filter(function (one) { return one.kind === "agent"; }).map(function (one) { return one.who; });
    // With ballots (version 5), each seat's word the round before is read before its ballot is written; and its
    // reason, where its memory hands it (version 7).
    var reasons = about.memory === "own" || about.memory === "all" ? {} : null;
    var before = about.ballots ? wordsBefore(s, about, kept, reasons) : {};
    if (reasons && kept && kept.before) about._was = { words: before, reasons: reasons, came: or(kept.before.outcome, "") };
    var questions = questionsOf(about);
    var asked = [];
    var nth = 1;
    var cost = 0;
    var tally = null;
    for (;;) {
      var question = asQuestion(about, questions, nth);
      var pre = question._pre;
      // Its discussion (version 8): asked first where it is `asked`, then talked over in the room where it is
      // `always` or more than half chose to.
      var discussion = discussionOf(about, questions[nth - 1]);
      var chose = null;
      if (discussion === "asked") {
        chose = whether(s, question, opened, kept, before);
        if (kept && about.seats_table) cost += ended(s, chose.question, kept, chose.said, chose.tally, before, null);
      }
      var talked = null;
      if (discussion === "always" || (chose && chose.tally.came === "passed")) {
        talked = discussed(s, question, agents);
        // Blind, each seat votes in its own channel, its ballot carrying the room's thread as it stood.
        if (blindly(about)) question._talk = talked.said;
      }
      // Asked alone in a ballot's thread of the room, a seat is told so; talked over, or with no room, as before.
      var mode = talked && !blindly(about) ? { from: "council/discussed.md" } : blindly(about) ? { from: "council/blind.md" }
        : about.room ? { from: "council/ballot.md", with: { room: about.room_name } } : { from: "council/independent.md" };
      // A question's words, where it says any, before the format it is answered in.
      var how = question._words ? [{ from: "council/question.md", with: { nth: nth, of: questions.length, words: question._words } }] : [];
      how.push({ from: "council/" + question.outcome + ".md", with: { yes: question.yes, no: question.no, scale: question.scale } });
      var asks = s.need(pre + "asks", "text.put", { parts: [{ from: "council.md", with: {
        council: about.council, channel: about.channel_name, seats: seats.length, asker: about.asker_name, asked: about.asked,
        mode: [mode], how: how,
      } }] });
      // Talked over in the room, open, each votes in that thread, which it is shown.
      var said = seated(s, question, asks.text, opened, talked && about.room && !blindly(about) ? talked : null, kept, before);
      var counting = { outcome: question.outcome, seats: said, needed: question.needed, yes: question.yes, no: question.no, scale: question.scale };
      // A score's bar (version 7), said only where it is set.
      if (question.pass > 0) counting.pass = question.pass;
      if (question.least > 0) counting.least = question.least;
      tally = s.need(pre + "tally", "council.tally", counting);
      asked.push({ said: said, tally: tally, chose: chose });
      var then = question._leads[tally.came];
      var last = !(typeof then === "number" && then > nth && then <= questions.length);
      if (kept && about.seats_table) {
        var says = asked.length > 1 ? asked.map(function (one) { return one.tally.says; }).join(" ") : tally.says;
        cost = ended(s, question, kept, said, tally, before, last ? { cost: cost, says: says } : null) + (last ? 0 : cost);
      }
      if (last) break;
      nth = then;
    }
    // Its captain, where it has one (version 9), asked once the last question has closed: its words under the count.
    var captain = captained(s, about, asked, tally);
    if (captain === null) throw WAIT;
    // Kept with the session (version 12), where its council's table has the room: read as every session's row is.
    if (captain.by && about.captain_kept && kept && kept.id) {
      var row = s.decide("captain-row", "record.update", { id: kept.id, fields: {
        captain: captain.by, captain_said: captain.words ? captain.words : "wrote nothing: " + captain.why,
      } });
      if (!row) throw WAIT;
    }
    var bare = about.report === "count";
    var body = (asked.length === 1 ? counted(asked[0], bare) : asked.map(function (one, at) {
      return "Question " + (at + 1) + ": " + counted(one, bare);
    }).join("\n\n")) + captainSaid(captain);
    var said = asked[asked.length - 1].said;
    var final = s.need("said", "channel.post", {
      channel: about.channel, thread: about.root, as: about.council, kind: "council",
      body: body,
    });
    s.need("told", "inbox.tell", {
      to: about.asker,
      says: "@" + about.council + " in #" + about.channel_name + ": " + tally.says,
      why: "council",
      about: about.root,
      place: about.channel,
      parts: [{ kind: "message", channel: about.channel, message: final.id }],
    });
    // With ballots (version 5), what they came to and nothing of their words, which the thread and the ballots hold;
    // of more than one question (version 7), what each came to, the last's the session's.
    var came = { came: tally.came, says: tally.says, figures: tally.figures };
    if (asked.length > 1) came.questions = asked.map(function (one) { return { came: one.tally.came, says: one.tally.says, figures: one.tally.figures }; });
    // Whether its captain wrote, and never what (version 9): its words are in the thread and its channel.
    if (captain.by) came.captain = captain.words ? "wrote" : "wrote nothing";
    if (about.ballots) return { end: "done", said: came };
    came.seats = said;
    return { end: "done", said: came };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
