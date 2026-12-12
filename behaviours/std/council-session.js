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

var meta = {
  name: "std/council-session",
  version: 6,
  description: "One asking of a council, held in a thread: its seats talk it over or answer each for itself, and what they come to is counted and told.",
  takes: [
    { name: "channel", kind: "text", says: "The channel's id." },
    { name: "channel_name", kind: "text", says: "What it is called." },
    { name: "root", kind: "text", says: "The message whose thread it is held in." },
    { name: "asked", kind: "text", says: "What the council was asked." },
    { name: "asker", kind: "text", says: "Who asked it, as an actor." },
    { name: "asker_name", kind: "text", default: "", says: "Who asked it, by name." },
    { name: "council", kind: "text", says: "What the council is called." },
    { name: "seats", kind: "list", says: "Its seats, each its `kind` and `who`, as `council.seated` read them." },
    { name: "mode", kind: "text", default: "independent", says: "`independent` or `discuss`." },
    { name: "outcome", kind: "text", default: "verdict", says: "`verdict`, `score` or `summary`." },
    { name: "needed", kind: "number", default: 0, says: "Of a verdict: how many have to approve." },
    { name: "yes", kind: "text", default: "approve", says: "Of a verdict: the word for it." },
    { name: "no", kind: "text", default: "reject", says: "Of a verdict: the word against it." },
    { name: "scale", kind: "number", default: 10, says: "Of a score: the highest there is." },
    { name: "turns", kind: "number", default: 6, says: "In `discuss`: how many turns at most." },
    { name: "within", kind: "text", default: "", says: "How long an agent's seat may take." },
    { name: "waits", kind: "text", default: "1d", says: "How long a person's seat is waited for." },
    { name: "project", kind: "text", default: "", says: "The project its council's tables are in." },
    { name: "sessions", kind: "text", default: "", says: "Its council's table of sessions, where it keeps one: this session is a row of it." },
    { name: "seats_table", kind: "text", default: "", says: "Its council's table of its seats' answers: each seat's answer is a row of it." },
    { name: "room", kind: "text", default: "", says: "Its council's room, by its id: where each seat is handed its ballot and answers. None: in the asking thread." },
    { name: "room_name", kind: "text", default: "", says: "What its council's room is called." },
    {
      name: "ballots", kind: "flag", default: false,
      says: "Whether each seat's answer is a ballot: a row of its council's ballots written before it is asked, an agent's answer that does not fit asked once more, and the session ending with what they came to and not their words.",
    },
    {
      name: "blind", kind: "flag", default: false,
      says: "Whether each agent seat answers in a channel of its own, kept to it and whoever applied the council, where no other seat reads it.",
    },
  ],
  does: ["channel.post", "discussion.next", "text.put", "agent.task", "shell", "council.tally", "inbox.tell",
    "council.about", "record.add", "record.update", "record.get", "rows.read", "channel.ensure", "channel.bring"],
  ends: ["done"],
  cases: [
    {
      name: "says in the thread who is asked",
      view: { about: { channel: "c1", root: "m1", council: "review", seats: [{ kind: "agent", who: "ann" }, { kind: "agent", who: "bo" }], mode: "independent", outcome: "verdict" }, done: [] },
      answer: { do: [{ key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council", body: "Asking 2 seats: ann and bo, each for itself, for a verdict." } }] },
    },
    {
      name: "counts the seats once each has answered",
      view: {
        about: { channel: "c1", channel_name: "shop", root: "m1", asked: "@review look", asker: "user:u1", asker_name: "Ada", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, within: "" },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Look." } },
          { key: "seat-1", do: "agent.task", status: "ended", output: { slot: "ann", decision: "approve", reply: "Fine.", cost_usd: 0.5, duration_ms: 2000 } },
        ],
      },
      answer: { do: [
        { key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council", body: "Asking 1 seat: ann, each for itself, for a verdict." } },
        { key: "asks", do: "text.put", with: { parts: [{ from: "council.md", with: { council: "review", channel: "shop", seats: 1, asker: "Ada", asked: "@review look",
          mode: [{ from: "council/independent.md" }], how: [{ from: "council/verdict.md", with: { yes: "approve", no: "reject", scale: 10 } }] } }] } },
        { key: "seat-1", do: "agent.task", with: { slot: "ann", channel: "c1", thread: "thread:m1", prompt: "Look.", options: ["approve", "reject"], asking: "m1:seat-1", within: "" } },
        { key: "tally", do: "council.tally", with: { outcome: "verdict", seats: [{ by: "ann", decision: "approve", words: "Fine.", cost_usd: 0.5, took_ms: 2000 }], needed: 0, yes: "approve", no: "reject", scale: 10 } },
      ] },
    },
    {
      name: "keeps the session as a row of its council's sessions as it begins, the second round of the branch it is about",
      view: {
        about: { channel: "c1", root: "m1", asked: "@review look again: the branch shop-12", asker: "user:u1", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", project: "shop", sessions: "shop-review-sessions", seats_table: "shop-review-seats" },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "about", do: "council.about", status: "ended", output: { about: "branch shop-12", kind: "branch", named: "shop-12" } },
          { key: "row", do: "record.add", status: "ended", output: { id: "s-3" } },
          { key: "rounds", do: "rows.read", status: "ended", output: { chosen: [{ id: "s-1", outcome: "failed" }, { id: "s-3", outcome: "asking" }] } },
        ],
      },
      answer: { do: [
        { key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council", body: "Asking 1 seat: ann, each for itself, for a verdict." } },
        { key: "about", do: "council.about", with: { asked: "@review look again: the branch shop-12", project: "shop" } },
        { key: "row", do: "record.add", with: { project: "shop", collection: "shop-review-sessions", fields: {
          title: "@review look again: the branch shop-12", asked_by: "user:u1", about: "branch shop-12", outcome: "asking",
          counted_as: "verdict", talked_over: false, seats: 1, channel: "c1", thread: "m1" } } },
        { key: "rounds", do: "rows.read", with: { project: "shop", collection: "shop-review-sessions", saying: { about: "branch shop-12" } } },
        { key: "round", do: "record.update", with: { id: "s-3", fields: { round: 2 } } },
      ] },
    },
    {
      name: "in its project's tables of councils, its row says its council and its rounds are its council's alone",
      view: {
        about: { channel: "c1", root: "m1", asked: "@review look again: the branch shop-12", asker: "user:u1", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", project: "shop", sessions: "review-councils", seats_table: "review-council-seats" },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "about", do: "council.about", status: "ended", output: { about: "branch shop-12", kind: "branch", named: "shop-12" } },
          { key: "row", do: "record.add", status: "ended", output: { id: "s-3" } },
          { key: "rounds", do: "rows.read", status: "ended", output: { chosen: [{ id: "s-3", outcome: "asking" }] } },
        ],
      },
      answer: { do: [
        { key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council", body: "Asking 1 seat: ann, each for itself, for a verdict." } },
        { key: "about", do: "council.about", with: { asked: "@review look again: the branch shop-12", project: "shop" } },
        { key: "row", do: "record.add", with: { project: "shop", collection: "review-councils", fields: {
          title: "@review look again: the branch shop-12", asked_by: "user:u1", about: "branch shop-12", outcome: "asking",
          counted_as: "verdict", talked_over: false, seats: 1, channel: "c1", thread: "m1", council: "review" } } },
        { key: "rounds", do: "rows.read", with: { project: "shop", collection: "review-councils", saying: { about: "branch shop-12", council: "review" } } },
        { key: "round", do: "record.update", with: { id: "s-3", fields: { round: 1 } } },
      ] },
    },
    {
      name: "with a room, says in the asking thread who is asked and where they answer",
      view: { about: { channel: "c1", root: "m1", council: "review", seats: [{ kind: "agent", who: "ann" }, { kind: "agent", who: "bo" }], mode: "independent", outcome: "verdict",
        room: "c2", room_name: "shop-review-room" }, done: [] },
      answer: { do: [{ key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council",
        body: "Asking 2 seats: ann and bo, each for itself, for a verdict. Each answers in #shop-review-room." } }] },
    },
    {
      name: "with a room, hands each agent seat a ballot there and asks it in that ballot's thread",
      view: {
        about: { channel: "c1", channel_name: "shop", root: "m1", asked: "@review look", asker: "user:u1", asker_name: "Ada", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, within: "",
          room: "c2", room_name: "shop-review-room" },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Look." } },
          { key: "ballot-1", do: "channel.post", status: "ended", output: { id: "b1" } },
        ],
      },
      answer: { do: [
        { key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council", body: "Asking 1 seat: ann, each for itself, for a verdict. Each answers in #shop-review-room." } },
        { key: "asks", do: "text.put", with: { parts: [{ from: "council.md", with: { council: "review", channel: "shop", seats: 1, asker: "Ada", asked: "@review look",
          mode: [{ from: "council/ballot.md", with: { room: "shop-review-room" } }], how: [{ from: "council/verdict.md", with: { yes: "approve", no: "reject", scale: 10 } }] } }] } },
        { key: "ballot-1", do: "channel.post", with: { channel: "c2",
          body: "Ballot 1 of 1, for ann: what review in #shop was asked by Ada, a verdict (approve or reject).\n\n> @\u200breview look" } },
        { key: "seat-1", do: "agent.task", with: { slot: "ann", channel: "c2", thread: "thread:b1", prompt: "Look.", options: ["approve", "reject"], asking: "m1:seat-1", within: "" } },
      ] },
    },
    {
      name: "with ballots, writes a seat's ballot as a row of its council's ballots before it is asked",
      view: {
        about: { channel: "c1", channel_name: "shop", root: "m1", asked: "@review look", asker: "user:u1", asker_name: "Ada", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, within: "30m",
          project: "shop", sessions: "council-sessions", seats_table: "council-ballots", ballots: true },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "about", do: "council.about", status: "ended", output: { about: "" } },
          { key: "row", do: "record.add", status: "ended", output: { id: "s-3" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Look." } },
        ],
      },
      answer: { do: [
        { key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council", body: "Asking 1 seat: ann, each for itself, for a verdict." } },
        { key: "about", do: "council.about", with: { asked: "@review look", project: "shop" } },
        { key: "row", do: "record.add", with: { project: "shop", collection: "council-sessions", fields: {
          title: "@review look", asked_by: "user:u1", about: "", outcome: "asking", counted_as: "verdict", talked_over: false, seats: 1,
          channel: "c1", thread: "m1", council: "review" } } },
        { key: "asks", do: "text.put", with: { parts: [{ from: "council.md", with: { council: "review", channel: "shop", seats: 1, asker: "Ada", asked: "@review look",
          mode: [{ from: "council/independent.md" }], how: [{ from: "council/verdict.md", with: { yes: "approve", no: "reject", scale: 10 } }] } }] } },
        { key: "ballot-row-1", do: "record.add", with: { project: "shop", collection: "council-ballots", fields: {
          title: "ann", council: "review", session: "s-3", seat: 1, question: 1, kind: "agent", round: 1, about: "",
          format: "verdict: approve or reject", handed: "@review look", within: "30m", word_before: "", status: "handed" } } },
      ] },
    },
    {
      name: "with ballots, an agent's answer that does not end with a word it counts is asked once more in the same thread",
      view: {
        about: { channel: "c1", channel_name: "shop", root: "m1", asked: "@review look", asker: "user:u1", asker_name: "Ada", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, within: "",
          ballots: true },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Look." } },
          { key: "seat-1", do: "agent.task", status: "ended", output: { slot: "ann", decision: null, reply: "It looks fine to me." } },
          { key: "seat-1-again-asks", do: "text.put", status: "ended", output: { text: "Again." } },
        ],
      },
      answer: { do: [
        { key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council", body: "Asking 1 seat: ann, each for itself, for a verdict." } },
        { key: "asks", do: "text.put", with: { parts: [{ from: "council.md", with: { council: "review", channel: "shop", seats: 1, asker: "Ada", asked: "@review look",
          mode: [{ from: "council/independent.md" }], how: [{ from: "council/verdict.md", with: { yes: "approve", no: "reject", scale: 10 } }] } }] } },
        { key: "seat-1", do: "agent.task", with: { slot: "ann", channel: "c1", thread: "thread:m1", prompt: "Look.", options: ["approve", "reject"], asking: "m1:seat-1", within: "" } },
        { key: "seat-1-again-asks", do: "text.put", with: { parts: [{ from: "council/again.md", with: { fits: "`approve` or `reject`" } }] } },
        { key: "seat-1-again", do: "agent.task", with: { slot: "ann", channel: "c1", thread: "thread:m1", prompt: "Again.", options: ["approve", "reject"], asking: "m1:seat-1:again", within: "" } },
      ] },
    },
    {
      name: "with ballots, a second miss is no answer",
      view: {
        about: { channel: "c1", channel_name: "shop", root: "m1", asked: "@review look", asker: "user:u1", asker_name: "Ada", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, within: "",
          ballots: true },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Look." } },
          { key: "seat-1", do: "agent.task", status: "ended", output: { slot: "ann", decision: null, reply: "It looks fine to me." } },
          { key: "seat-1-again-asks", do: "text.put", status: "ended", output: { text: "Again." } },
          { key: "seat-1-again", do: "agent.task", status: "ended", output: { slot: "ann", decision: null, reply: "Still fine." } },
        ],
      },
      answer: { do: [
        { key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council", body: "Asking 1 seat: ann, each for itself, for a verdict." } },
        { key: "asks", do: "text.put", with: { parts: [{ from: "council.md", with: { council: "review", channel: "shop", seats: 1, asker: "Ada", asked: "@review look",
          mode: [{ from: "council/independent.md" }], how: [{ from: "council/verdict.md", with: { yes: "approve", no: "reject", scale: 10 } }] } }] } },
        { key: "seat-1", do: "agent.task", with: { slot: "ann", channel: "c1", thread: "thread:m1", prompt: "Look.", options: ["approve", "reject"], asking: "m1:seat-1", within: "" } },
        { key: "seat-1-again-asks", do: "text.put", with: { parts: [{ from: "council/again.md", with: { fits: "`approve` or `reject`" } }] } },
        { key: "seat-1-again", do: "agent.task", with: { slot: "ann", channel: "c1", thread: "thread:m1", prompt: "Again.", options: ["approve", "reject"], asking: "m1:seat-1:again", within: "" } },
        { key: "tally", do: "council.tally", with: { outcome: "verdict", seats: [{ by: "ann", decision: "", words: "could not answer: twice it did not end with `approve` or `reject`", answered: false, again: true }],
          needed: 0, yes: "approve", no: "reject", scale: 10 } },
      ] },
    },
    {
      name: "with ballots, it ends saying what they came to and nothing of their words",
      view: {
        about: { channel: "c1", channel_name: "shop", root: "m1", asked: "@review look", asker: "user:u1", asker_name: "Ada", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, within: "",
          ballots: true },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Look." } },
          { key: "seat-1", do: "agent.task", status: "ended", output: { slot: "ann", decision: "approve", reply: "Fine.", cost_usd: 0.5, duration_ms: 2000 } },
          { key: "tally", do: "council.tally", status: "ended", output: { came: "passed", says: "Approved: 1 of 1.", figures: { approved: 1 }, decisions: ["approve"] } },
          { key: "said", do: "channel.post", status: "ended", output: { id: "m3" } },
          { key: "told", do: "inbox.tell", status: "ended", output: {} },
        ],
      },
      answer: { end: "done", said: { came: "passed", says: "Approved: 1 of 1.", figures: { approved: 1 } } },
    },
    {
      name: "blind, says in the asking thread that each answers in a channel of its own",
      view: { about: { channel: "c1", root: "m1", council: "review", seats: [{ kind: "agent", who: "ann" }, { kind: "agent", who: "bo" }], mode: "independent", outcome: "verdict",
        room: "c2", room_name: "shop-review-room", blind: true }, done: [] },
      answer: { do: [{ key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council",
        body: "Asking 2 seats: ann and bo, each for itself, for a verdict. Each answers in a channel of its own." } }] },
    },
    {
      name: "blind, makes a seat's channel kept to it, brings its agent in to answer, hands its ballot there and asks it in that ballot's thread",
      view: {
        about: { channel: "c1", channel_name: "shop", root: "m1", asked: "@review look", asker: "user:u1", asker_name: "Ada", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, within: "",
          project: "shop", room: "c2", room_name: "shop-review-room", blind: true },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Look." } },
          { key: "seat-channel-1", do: "channel.ensure", status: "ended", output: { id: "k1" } },
          { key: "seat-in-1", do: "channel.bring", status: "ended", output: { brought: true } },
          { key: "ballot-1", do: "channel.post", status: "ended", output: { id: "b1" } },
        ],
      },
      answer: { do: [
        { key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council",
          body: "Asking 1 seat: ann, each for itself, for a verdict. Each answers in a channel of its own." } },
        { key: "asks", do: "text.put", with: { parts: [{ from: "council.md", with: { council: "review", channel: "shop", seats: 1, asker: "Ada", asked: "@review look",
          mode: [{ from: "council/blind.md" }], how: [{ from: "council/verdict.md", with: { yes: "approve", no: "reject", scale: 10 } }] } }] } },
        { key: "seat-channel-1", do: "channel.ensure", with: { name: "@review in #shop · ann", project: "shop", kept: true,
          topic: "Where ann answers the ballots of @review in #shop, kept to it and whoever applied the council." } },
        { key: "seat-in-1", do: "channel.bring", with: { channel: "k1", agent: "ann" } },
        { key: "ballot-1", do: "channel.post", with: { channel: "k1",
          body: "Ballot 1 of 1, for ann: what review in #shop was asked by Ada, a verdict (approve or reject).\n\n> @\u200breview look" } },
        { key: "seat-1", do: "agent.task", with: { slot: "ann", channel: "k1", thread: "thread:b1", prompt: "Look.", options: ["approve", "reject"], asking: "m1:seat-1", within: "" } },
      ] },
    },
    {
      name: "blind, a seat whose agent could not be brought into its channel has not answered, saying why",
      view: {
        about: { channel: "c1", channel_name: "shop", root: "m1", asked: "@review look", asker: "user:u1", asker_name: "Ada", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, within: "",
          project: "shop", blind: true },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Look." } },
          { key: "seat-channel-1", do: "channel.ensure", status: "ended", output: { id: "k1" } },
          { key: "seat-in-1", do: "channel.bring", status: "failed", why: "`ann` works with no wall" },
        ],
      },
      answer: { do: [
        { key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council",
          body: "Asking 1 seat: ann, each for itself, for a verdict. Each answers in a channel of its own." } },
        { key: "asks", do: "text.put", with: { parts: [{ from: "council.md", with: { council: "review", channel: "shop", seats: 1, asker: "Ada", asked: "@review look",
          mode: [{ from: "council/blind.md" }], how: [{ from: "council/verdict.md", with: { yes: "approve", no: "reject", scale: 10 } }] } }] } },
        { key: "seat-channel-1", do: "channel.ensure", with: { name: "@review in #shop · ann", project: "shop", kept: true,
          topic: "Where ann answers the ballots of @review in #shop, kept to it and whoever applied the council." } },
        { key: "seat-in-1", do: "channel.bring", with: { channel: "k1", agent: "ann" } },
        { key: "tally", do: "council.tally", with: { outcome: "verdict", seats: [{ by: "ann", decision: "", words: "could not answer: it could not be brought into its channel: `ann` works with no wall", answered: false }],
          needed: 0, yes: "approve", no: "reject", scale: 10 } },
      ] },
    },
  ],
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
  this.decided.push({ key: key, do: does, with: given || {} });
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
  return seat.kind === "agent" ? seat.who : seat.kind === "person" ? "@" + seat.who : "`" + seat.who + "`";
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

// The agents of the council talk it over in the thread, a turn at a time,
// until they agree or have had as many turns as it allows.
function discussed(s, about, agents) {
  var place = { channel: about.channel, thread: about.root };
  // With a room (version 4), in a thread of it the channel's bot opens, never in the asking thread.
  if (about.room) {
    var talk = s.need("talk", "channel.post", { channel: about.room, body: "Talking over what " + about.council + " in #" + about.channel_name +
      " was asked by " + about.asker_name + ", before each answers.\n\n" + quoted(about.asked) });
    place = { channel: about.room, thread: talk.id };
  }
  var settings = { agents: agents, turns: or(about.turns, 6), agreeing: "all" };
  var at = s.need("first", "discussion.next", { settings: settings, stretch: { agents: agents, spoken: [], first: "" } });
  while (at.came === "turn") {
    var others = agents.filter(function (one) { return one !== at.slot; });
    var asks = s.need("talk-" + at.nth, "text.put", { parts: [{ from: "council/discuss.md", with: {
      council: about.council, channel: about.channel_name, others: listed(others), asker: about.asker_name,
      asked: about.asked, nth: at.nth, turns: or(about.turns, 6),
    } }] });
    var turn = s.decide("turn-" + at.nth, "agent.task", {
      slot: at.slot, channel: place.channel, thread: "thread:" + place.thread, prompt: asks.text,
      options: ["reply", "agree"], asking: about.root + ":turn-" + at.nth, within: or(about.within, ""),
    });
    if (!turn) throw WAIT;
    // A turn that could not be taken says nothing, and the talk goes on.
    var word = turn.status === "ended" ? or((turn.output || {}).decision, "reply") : "reply";
    at = s.need("next-" + at.nth, "discussion.next", { settings: settings, stretch: at.then, slot: at.slot, decision: word });
  }
  return place;
}

// What was asked, quoted in the room, with no `@` in it read as naming anybody there: a ballot is the bot's, and what
// it names would be asked.
function quoted(asked) {
  return String(or(asked, "")).split("\n").map(function (line) { return "> " + line.replace(/@/g, "@\u200b"); }).join("\n");
}

// What a seat is asked to come to, as its ballot says it.
function asking(about) {
  if (about.outcome === "verdict") return "a verdict (" + about.yes + " or " + about.no + ")";
  if (about.outcome === "score") return "a score from 0 to " + or(about.scale, 10);
  return "what they make of it";
}

// A seat's ballot, said in the room by the channel's bot (version 4), or in its seat channel by the project's
// conductor (version 6, `into`): the `n`th of the session's, and its thread is where the seat answers.
function ballot(s, about, seat, n, into) {
  var of = (about.seats || []).length;
  return s.decide("ballot-" + n, "channel.post", { channel: into,
    body: "Ballot " + n + " of " + of + ", for " + seat.who + ": what " + about.council + " in #" + about.channel_name + " was asked by " +
      about.asker_name + ", " + asking(about) + ".\n\n" + quoted(about.asked) });
}

// Whether the session is blind (version 6): each agent seat in a channel of its own. Not where its seats talk it over
// first, which is in the room, and which a blind council is refused with as it is applied.
function blindly(about) {
  return !!about.blind && about.mode !== "discuss";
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
    var key = "seat-" + (at + 1);
    var one = null;
    if (about.ballots && kept && about.seats_table && !balloted(s, about, kept, before, seat, at + 1)) {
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
      one = s.decide(key, "agent.task", {
        slot: seat.who, channel: place.channel, thread: "thread:" + place.thread, prompt: prompt,
        options: options(about), asking: about.root + ":" + key, within: or(about.within, ""),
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
  if (about.outcome === "score") return "score: 0 to " + or(about.scale, 10);
  return "summary";
}

// A seat's ballot as a row of its council's ballots (version 5), written before it is asked: the settled step, or
// nothing while it is written. A row that could not be written is gone without, and the seat is asked all the same.
function balloted(s, about, kept, before, seat, n) {
  var by = seat.kind === "person" ? "@" + seat.who : seat.who;
  return s.decide("ballot-row-" + n, "record.add", { project: about.project, collection: about.seats_table, fields: {
    title: by, council: about.council, session: kept.id, seat: n, question: 1, kind: KINDS[seat.kind] || seat.kind || "",
    round: kept.round, about: kept.about, format: format(about), handed: about.asked,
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

// What each seat of the round before said, by who sat, read as this one's seats are asked or answer.
function wordsBefore(s, about, kept) {
  var before = {};
  if (!kept || !kept.before || !about.seats_table) return before;
  var then = s.decide("before", "rows.read", { project: about.project, collection: about.seats_table, saying: { session: kept.before.id } });
  if (!then) throw WAIT;
  ((then.output || {}).chosen || []).forEach(function (one) { before[one.title] = or(one.word, ""); });
  return before;
}

// Each seat's answer a row of the seats, and the session's row written
// what it came to and what changed since the round before. Waits until
// each is written, or could not be. With ballots (version 5), each seat's
// row was written as it was handed, and is written what it came to.
function ended(s, about, kept, said, tally, before) {
  var words = (tally.decisions || []);
  var was = null;
  if (!about.ballots) before = wordsBefore(s, about, kept);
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
      var handed = s.done["ballot-row-" + (at + 1)];
      var id = handed && handed.status === "ended" ? (handed.output || {}).id : "";
      if (!id) return;
      var answered = s.decide("ballot-answered-" + (at + 1), "record.update", { id: id, fields: {
        word: word, reason: one.words, status: one.answered === false ? "unanswered" : "answered", asked_again: !!one.again,
        program: or(one.program, ""), model: or(one.model, ""), cost: or(one.cost_usd, null), seconds: seconds,
      } });
      if (!answered) all = false;
      return;
    }
    var added = s.decide("seat-row-" + (at + 1), "record.add", { project: about.project, collection: about.seats_table, fields: ofCouncil({
      title: one.by, session: kept.id, kind: KINDS[seat.kind] || seat.kind || "", round: kept.round, about: kept.about,
      word: word, word_before: kept.before ? or(before[one.by], "") : "", reason: one.words, answered: one.answered !== false,
      cost: or(one.cost_usd, null), seconds: seconds,
    }, about) });
    if (!added) all = false;
  });
  var outcome = or(tally.came, "");
  if (kept.before && was && was !== outcome) changed.unshift(was + " → " + outcome);
  var since = !kept.before ? "" : changed.length > 0 ? changed.join("; ") : "Nothing changed";
  var done = s.decide("row-ended", "record.update", { id: kept.id, fields: {
    outcome: outcome, came_to: tally.says, since_last_round: since, cost: cost > 0 ? Math.round(cost * 10000) / 10000 : null,
  } });
  if (!done || !all) throw WAIT;
}

function next(view) {
  var s = new Steps(view);
  var about = view.about || {};
  var seats = about.seats || [];
  try {
    var how = about.mode === "discuss" ? "after talking it over" : "each for itself";
    var opened = s.need("opened", "channel.post", {
      channel: about.channel, thread: about.root, as: about.council, kind: "council",
      body: "Asking " + seats.length + (seats.length === 1 ? " seat: " : " seats: ") + listed(seats.map(named)) + ", " + how +
        ", for a" + (about.outcome === "verdict" ? " verdict." : " " + about.outcome + ".") +
        (blindly(about) ? " Each answers in a channel of its own." : about.room ? " Each answers in #" + about.room_name + "." : ""),
    });
    var kept = begun(s, about);
    var talked = null;
    if (about.mode === "discuss") {
      talked = discussed(s, about, seats.filter(function (one) { return one.kind === "agent"; }).map(function (one) { return one.who; }));
    }
    // Asked alone in a ballot's thread of the room, a seat is told so; talked over, or with no room, as before.
    var mode = about.mode === "discuss" ? { from: "council/discussed.md" } : blindly(about) ? { from: "council/blind.md" }
      : about.room ? { from: "council/ballot.md", with: { room: about.room_name } } : { from: "council/independent.md" };
    var asks = s.need("asks", "text.put", { parts: [{ from: "council.md", with: {
      council: about.council, channel: about.channel_name, seats: seats.length, asker: about.asker_name, asked: about.asked,
      mode: [mode],
      how: [{ from: "council/" + about.outcome + ".md", with: { yes: about.yes, no: about.no, scale: about.scale } }],
    } }] });
    // With ballots (version 5), each seat's word the round before is read before its ballot is written.
    var before = about.ballots ? wordsBefore(s, about, kept) : {};
    var said = seated(s, about, asks.text, opened, about.mode === "discuss" && about.room ? talked : null, kept, before);
    var tally = s.need("tally", "council.tally", {
      outcome: about.outcome, seats: said, needed: about.needed, yes: about.yes, no: about.no, scale: about.scale,
    });
    if (kept && about.seats_table) ended(s, about, kept, said, tally, before);
    var lines = said.map(function (one, at) {
      var word = or((tally.decisions || [])[at], one.decision);
      return "- " + one.by + (word !== "" ? " (" + word + ")" : "") + ": " + one.words.split("\n")[0];
    });
    var final = s.need("said", "channel.post", {
      channel: about.channel, thread: about.root, as: about.council, kind: "council",
      body: tally.says + "\n\n" + lines.join("\n"),
    });
    s.need("told", "inbox.tell", {
      to: about.asker,
      says: "@" + about.council + " in #" + about.channel_name + ": " + tally.says,
      why: "council",
      about: about.root,
      place: about.channel,
      parts: [{ kind: "message", channel: about.channel, message: final.id }],
    });
    // With ballots (version 5), what they came to and nothing of their words, which the thread and the ballots hold.
    if (about.ballots) return { end: "done", said: { came: tally.came, says: tally.says, figures: tally.figures } };
    return { end: "done", said: { came: tally.came, says: tally.says, figures: tally.figures, seats: said } };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
