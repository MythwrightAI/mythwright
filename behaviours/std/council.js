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

var meta = {
  name: "std/council",
  process_name: "@${params.name}",
  version: 8,
  description: "A member of a channel made of several seats, asked one thing with an @, whose answers are counted.",
  takes: [
    { name: "channel", kind: "text", says: "The channel it is a member of." },
    { name: "name", kind: "text", default: "council", says: "What it is called. People ask it as @name." },
    {
      name: "seats", kind: "list",
      says: "Who sits on it, each `agent:<name>` (a turn of that agent), `person:<handle>` (asked in their inbox) or `bot:<command>` (what the command prints).",
    },
    {
      name: "askers", kind: "list", default: [],
      says: "Which agents may ask it beside people, each `agent:<name>`; an agent that sits on it may not. None, if empty: only a person asks it.",
    },
    { name: "mode", kind: "text", default: "independent", says: "`independent`: each seat answers for itself. `discuss`: its agents talk it over in the thread first, then each answers." },
    { name: "outcome", kind: "text", default: "verdict", says: "What the answers are counted as: a `verdict` (approved or not), a `score`, or a `summary` of what each said." },
    { name: "needed", kind: "number", default: 0, says: "Of a verdict: how many seats have to approve. More than half, if 0." },
    { name: "yes", kind: "text", default: "approve", says: "Of a verdict: the word a seat approves with." },
    { name: "no", kind: "text", default: "reject", says: "Of a verdict: the word a seat says it should not be with." },
    { name: "scale", kind: "number", default: 10, says: "Of a score: the highest there is." },
    { name: "turns", kind: "number", default: 6, says: "In `discuss`: how many turns its agents take before each answers, at most; from 1 to 20." },
    { name: "within", kind: "text", default: "", says: "How long an agent's seat may take, as `30m`; past it, it has not answered. None, if empty." },
    { name: "waits", kind: "text", default: "1d", says: "How long a person's seat is waited for, as `4h`; past it, they have not answered." },
    {
      name: "blind", kind: "text", default: "",
      says: "`yes`: each agent that sits answers in a channel of its own, kept to it and whoever applied the council, and reads no other seat's answer; it takes walls, agents for every seat, `independent` answers and `agents:write`. `no`: every seat answers in the council's room, which anybody who reads channels reads. Empty: blind where every seat can be kept apart, else open.",
    },
  ],
  // A channel may be a project's or nobody's, whatever this was applied
  // for: so it hears the whole factory, and holds itself to its own.
  // And as the daemon starts, to carry what it kept before into its project's tables of councils (version 3).
  hears: [{ name: "asked", on: "channel.message", scope: "fleet" }, { name: "started", on: "system.started" }],
  does: ["council.seated", "channel.ensure", "channel.join", "channel.leave", "collection.ensure", "council.carried", "channel.may_bring"],
  ends: ["on"],
  stops: [{ do: "channel.leave", with: { channel: "${state.channel}", name: "${params.name}", kind: "council" } }],
  cases: [
    {
      name: "reads its seats before it takes part",
      view: { about: { channel: "shop", name: "review", seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0 }, done: [] },
      answer: { do: [{ key: "seats", do: "council.seated", with: { seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0 } }] },
    },
    {
      name: "passes by a message that does not name it",
      view: { about: {}, kept: { channel: "c1", called: "review" }, heard: { data: { channel: "c1", mentions: ["ann"], author_kind: "user" } }, done: [] },
      answer: { end: "on" },
    },
    {
      name: "reads who may ask it beside people with its seats, where any is said",
      view: { about: { channel: "shop", name: "review", seats: ["agent:ann"], askers: ["agent:cleo"], mode: "independent", outcome: "verdict", needed: 0 }, done: [] },
      answer: { do: [{ key: "seats", do: "council.seated", with: { seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0, askers: ["agent:cleo"] } }] },
    },
    {
      name: "keeps who may ask it beside people with its seats",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann"], askers: ["agent:cleo"], mode: "independent", outcome: "verdict", needed: 0 },
        done: [
          { key: "seats", status: "ended", output: { seats: [{ kind: "agent", who: "ann" }], askers: ["agent:cleo"] } },
          { key: "channel", status: "ended", output: { id: "c1", name: "shop" } },
          { key: "join", status: "ended", output: { called: "review" } },
          { key: "room", status: "ended", output: { id: "c2", name: "shop-review-room" } },
        ],
      },
      answer: { do: [
        { key: "seats", do: "council.seated", with: { seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0, askers: ["agent:cleo"] } },
        { key: "channel", do: "channel.ensure", with: { name: "shop" } },
        { key: "join", do: "channel.join", with: { channel: "c1", name: "review", kind: "council" } },
        { key: "room", do: "channel.ensure", with: { name: "shop-review-room", topic: "Where the seats of @review in #shop answer, a ballot each." } },
        { key: "remember", do: "set", with: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }], tables: null, room: { id: "c2", name: "shop-review-room" }, ballots: true, askers: ["agent:cleo"] } },
      ] },
    },
    {
      name: "set again with no askers, it forgets those it kept",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann"], askers: [], mode: "independent", outcome: "verdict", needed: 0 },
        kept: { channel: "c1", called: "review", askers: ["agent:cleo"] },
        done: [
          { key: "seats", status: "ended", output: { seats: [{ kind: "agent", who: "ann" }], askers: [] } },
          { key: "channel", status: "ended", output: { id: "c1", name: "shop" } },
          { key: "join", status: "ended", output: { called: "review" } },
          { key: "room", status: "ended", output: { id: "c2", name: "shop-review-room" } },
        ],
      },
      answer: { do: [
        { key: "seats", do: "council.seated", with: { seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0 } },
        { key: "channel", do: "channel.ensure", with: { name: "shop" } },
        { key: "join", do: "channel.join", with: { channel: "c1", name: "review", kind: "council" } },
        { key: "room", do: "channel.ensure", with: { name: "shop-review-room", topic: "Where the seats of @review in #shop answer, a ballot each." } },
        { key: "remember", do: "set", with: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }], tables: null, room: { id: "c2", name: "shop-review-room" }, ballots: true, askers: [] } },
      ] },
    },
    {
      name: "by default is asked only by a person",
      view: { about: {}, kept: { channel: "c1", called: "review" }, heard: { data: { channel: "c1", mentions: ["review"], author: "agent:cleo", author_kind: "agent" } }, done: [] },
      answer: { end: "on" },
    },
    {
      name: "an agent it does not list among its askers is not heard",
      view: { about: { askers: ["agent:cleo"] }, kept: { channel: "c1", called: "review", askers: ["agent:cleo"] },
        heard: { data: { channel: "c1", mentions: ["review"], author: "agent:dan", author_kind: "agent" } }, done: [] },
      answer: { end: "on" },
    },
    {
      name: "a bot is not heard, even one of a name it lists",
      view: { about: {}, kept: { channel: "c1", called: "review", askers: ["agent:cleo"] },
        heard: { data: { channel: "c1", mentions: ["review"], author: "bot:cleo", author_kind: "bot" } }, done: [] },
      answer: { end: "on" },
    },
    {
      name: "an agent it lists among its askers is heard as a person is, named as who asked",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann"], askers: ["agent:cleo"], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, turns: 6, within: "", waits: "1d" },
        kept: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }], askers: ["agent:cleo"],
          tables: { project: "shop", sessions: "review-councils", seats: "review-council-seats", view: "@review" } },
        heard: { data: { channel: "c1", channel_name: "shop", project: "shop", id: "m1", mentions: ["review"], author: "agent:cleo", author_kind: "agent", author_name: "cleo", body: "@review look at shop-12" } },
        done: [],
      },
      answer: { do: [{ key: "session", do: "start", with: { blueprint: "std/council-session", as: "council-review-m1", with: {
        channel: "c1", channel_name: "shop", root: "m1", asked: "@review look at shop-12", asker: "agent:cleo", asker_name: "cleo",
        council: "review", seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict",
        needed: 0, yes: "approve", no: "reject", scale: 10, turns: 6, within: "", waits: "1d",
        project: "shop", sessions: "review-councils", seats_table: "review-council-seats", room: "", room_name: "",
      } } }] },
    },
    {
      name: "a message said for a person under a grant naming it alone is that person's ask, through the agent",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, turns: 6, within: "", waits: "1d" },
        kept: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }],
          tables: { project: "shop", sessions: "review-councils", seats: "review-council-seats", view: "@review" } },
        heard: { data: { channel: "c1", channel_name: "shop", project: "shop", id: "m1", mentions: ["review"], author: "agent:cleo", author_kind: "agent", author_name: "cleo",
          for: "user:u1", for_name: "Ada", grant: "grt_1", naming: "review", body: "@review look at shop-12" } },
        done: [],
      },
      answer: { do: [{ key: "session", do: "start", with: { blueprint: "std/council-session", as: "council-review-m1", with: {
        channel: "c1", channel_name: "shop", root: "m1", asked: "@review look at shop-12", asker: "user:u1", asker_name: "Ada · through cleo",
        council: "review", seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict",
        needed: 0, yes: "approve", no: "reject", scale: 10, turns: 6, within: "", waits: "1d",
        project: "shop", sessions: "review-councils", seats_table: "review-council-seats", room: "", room_name: "",
      } } }] },
    },
    {
      name: "a message said under a grant by an agent that sits on it is not heard",
      view: { about: {}, kept: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }] },
        heard: { data: { channel: "c1", mentions: ["review"], author: "agent:ann", author_kind: "agent", for: "user:u1", for_name: "Ada", naming: "review" } }, done: [] },
      answer: { end: "on" },
    },
    {
      name: "a message said under a grant that names another member is not heard",
      view: { about: {}, kept: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }] },
        heard: { data: { channel: "c1", mentions: ["review"], author: "agent:cleo", author_kind: "agent", for: "user:u1", for_name: "Ada", naming: "design" } }, done: [] },
      answer: { end: "on" },
    },
    {
      name: "holds a session in the thread of what asked it",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann", "agent:bo"], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, turns: 6, within: "", waits: "1d" },
        kept: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }, { kind: "agent", who: "bo" }],
          tables: { project: "shop", sessions: "review-councils", seats: "review-council-seats", view: "@review" } },
        heard: { data: { channel: "c1", channel_name: "shop", project: "shop", id: "m1", mentions: ["review"], author: "user:u1", author_kind: "user", author_name: "Ada", body: "@review look at shop-12" } },
        done: [],
      },
      answer: { do: [{ key: "session", do: "start", with: { blueprint: "std/council-session", as: "council-review-m1", with: {
        channel: "c1", channel_name: "shop", root: "m1", asked: "@review look at shop-12", asker: "user:u1", asker_name: "Ada",
        council: "review", seats: [{ kind: "agent", who: "ann" }, { kind: "agent", who: "bo" }], mode: "independent", outcome: "verdict",
        needed: 0, yes: "approve", no: "reject", scale: 10, turns: 6, within: "", waits: "1d",
        project: "shop", sessions: "review-councils", seats_table: "review-council-seats", room: "", room_name: "",
      } } }] },
    },
    {
      name: "makes sure of its room, of its channel's project, as it is applied",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0 },
        done: [
          { key: "seats", status: "ended", output: { seats: [{ kind: "agent", who: "ann" }] } },
          { key: "channel", status: "ended", output: { id: "c1", name: "shop", project: "shop" } },
          { key: "join", status: "ended", output: { called: "review" } },
        ],
      },
      answer: { do: [
        { key: "seats", do: "council.seated", with: { seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0 } },
        { key: "channel", do: "channel.ensure", with: { name: "shop" } },
        { key: "join", do: "channel.join", with: { channel: "c1", name: "review", kind: "council" } },
        { key: "room", do: "channel.ensure", with: { name: "shop-review-room", topic: "Where the seats of @review in #shop answer, a ballot each.", project: "shop" } },
      ] },
    },
    {
      name: "of a channel that is no project's, its room is of none",
      view: {
        about: { channel: "lounge", name: "review", seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0 },
        done: [
          { key: "seats", status: "ended", output: { seats: [{ kind: "agent", who: "ann" }] } },
          { key: "channel", status: "ended", output: { id: "c1", name: "lounge" } },
          { key: "join", status: "ended", output: { called: "review" } },
          { key: "room", status: "ended", output: { id: "c2", name: "lounge-review-room" } },
        ],
      },
      answer: { do: [
        { key: "seats", do: "council.seated", with: { seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0 } },
        { key: "channel", do: "channel.ensure", with: { name: "lounge" } },
        { key: "join", do: "channel.join", with: { channel: "c1", name: "review", kind: "council" } },
        { key: "room", do: "channel.ensure", with: { name: "lounge-review-room", topic: "Where the seats of @review in #lounge answer, a ballot each." } },
        { key: "remember", do: "set", with: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }], tables: null, room: { id: "c2", name: "lounge-review-room" }, ballots: true } },
      ] },
    },
    {
      name: "with a room, a session asks its seats there",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, turns: 6, within: "", waits: "1d" },
        kept: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }], room: { id: "c2", name: "shop-review-room" },
          tables: { project: "shop", sessions: "review-councils", seats: "review-council-seats", view: "@review" } },
        heard: { data: { channel: "c1", channel_name: "shop", project: "shop", id: "m1", mentions: ["review"], author: "user:u1", author_kind: "user", author_name: "Ada", body: "@review look at shop-12" } },
        done: [],
      },
      answer: { do: [{ key: "session", do: "start", with: { blueprint: "std/council-session", as: "council-review-m1", with: {
        channel: "c1", channel_name: "shop", root: "m1", asked: "@review look at shop-12", asker: "user:u1", asker_name: "Ada",
        council: "review", seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict",
        needed: 0, yes: "approve", no: "reject", scale: 10, turns: 6, within: "", waits: "1d",
        project: "shop", sessions: "review-councils", seats_table: "review-council-seats", room: "c2", room_name: "shop-review-room",
      } } }] },
    },
    {
      name: "declares its project's tables of sessions and ballots, kept to whoever holds private:councils, as it is applied",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0 },
        done: [
          { key: "seats", status: "ended", output: { seats: [{ kind: "agent", who: "ann" }] } },
          { key: "channel", status: "ended", output: { id: "c1", name: "shop", project: "shop" } },
          { key: "join", status: "ended", output: { called: "review" } },
          { key: "room", status: "ended", output: { id: "c2", name: "shop-review-room" } },
          { key: "sessions-table", status: "ended", output: {} },
          { key: "ballots-table", status: "ended", output: {} },
          { key: "carried", status: "ended", output: { carried: true } },
          { key: "blind", status: "ended", output: { held: true, out: [] } },
        ],
      },
      answer: { do: [
        { key: "seats", do: "council.seated", with: { seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0 } },
        { key: "channel", do: "channel.ensure", with: { name: "shop" } },
        { key: "join", do: "channel.join", with: { channel: "c1", name: "review", kind: "council" } },
        { key: "room", do: "channel.ensure", with: { name: "shop-review-room", topic: "Where the seats of @review in #shop answer, a ballot each.", project: "shop" } },
        { key: "sessions-table", do: "collection.ensure", with: keptSessionsTable("shop") },
        { key: "ballots-table", do: "collection.ensure", with: ballotsTable("shop") },
        { key: "carried", do: "council.carried", with: { project: "shop", council: "review", sessions: "council-sessions", seats: "council-ballots" } },
        { key: "blind", do: "channel.may_bring", with: { agents: ["ann"] } },
        { key: "remember", do: "set", with: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }],
          tables: { project: "shop", sessions: "council-sessions", seats: "council-ballots", view: "@review" }, room: { id: "c2", name: "shop-review-room" }, ballots: true, blind: true } },
      ] },
    },
    {
      name: "left to its usual, a council whose seat cannot be kept apart is open, and keeps why",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0, blind: "" },
        done: [
          { key: "seats", status: "ended", output: { seats: [{ kind: "agent", who: "ann" }] } },
          { key: "channel", status: "ended", output: { id: "c1", name: "shop", project: "shop" } },
          { key: "join", status: "ended", output: { called: "review" } },
          { key: "room", status: "ended", output: { id: "c2", name: "shop-review-room" } },
          { key: "sessions-table", status: "ended", output: {} },
          { key: "ballots-table", status: "ended", output: {} },
          { key: "carried", status: "ended", output: { carried: true } },
          { key: "blind", status: "ended", output: { held: true, out: [{ agent: "ann", why: "`ann` works with no wall", rule: "an agent with no wall is in no channel kept to its members", way: "Give it a wall" }] } },
        ],
      },
      answer: { do: [
        { key: "seats", do: "council.seated", with: { seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0 } },
        { key: "channel", do: "channel.ensure", with: { name: "shop" } },
        { key: "join", do: "channel.join", with: { channel: "c1", name: "review", kind: "council" } },
        { key: "room", do: "channel.ensure", with: { name: "shop-review-room", topic: "Where the seats of @review in #shop answer, a ballot each.", project: "shop" } },
        { key: "sessions-table", do: "collection.ensure", with: keptSessionsTable("shop") },
        { key: "ballots-table", do: "collection.ensure", with: ballotsTable("shop") },
        { key: "carried", do: "council.carried", with: { project: "shop", council: "review", sessions: "council-sessions", seats: "council-ballots" } },
        { key: "blind", do: "channel.may_bring", with: { agents: ["ann"] } },
        { key: "remember", do: "set", with: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }],
          tables: { project: "shop", sessions: "council-sessions", seats: "council-ballots", view: "@review" }, room: { id: "c2", name: "shop-review-room" }, ballots: true,
          open_because: "`ann` works with no wall, and an agent with no wall is in no channel kept to its members" } },
      ] },
    },
    {
      name: "set blind with a seat that cannot be kept apart, it is refused, saying which and what to do",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0, blind: "yes" },
        done: [
          { key: "seats", status: "ended", output: { seats: [{ kind: "agent", who: "ann" }] } },
          { key: "channel", status: "ended", output: { id: "c1", name: "shop", project: "shop" } },
          { key: "join", status: "ended", output: { called: "review" } },
          { key: "room", status: "ended", output: { id: "c2", name: "shop-review-room" } },
          { key: "sessions-table", status: "ended", output: {} },
          { key: "ballots-table", status: "ended", output: {} },
          { key: "carried", status: "ended", output: { carried: true } },
          { key: "blind", status: "ended", output: { held: true, out: [{ agent: "ann", why: "`ann` works with no wall", rule: "an agent with no wall is in no channel kept to its members", way: "Give it a wall" }] } },
        ],
      },
      answer: { do: [
        { key: "seats", do: "council.seated", with: { seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0 } },
        { key: "channel", do: "channel.ensure", with: { name: "shop" } },
        { key: "join", do: "channel.join", with: { channel: "c1", name: "review", kind: "council" } },
        { key: "room", do: "channel.ensure", with: { name: "shop-review-room", topic: "Where the seats of @review in #shop answer, a ballot each.", project: "shop" } },
        { key: "sessions-table", do: "collection.ensure", with: keptSessionsTable("shop") },
        { key: "ballots-table", do: "collection.ensure", with: ballotsTable("shop") },
        { key: "carried", do: "council.carried", with: { project: "shop", council: "review", sessions: "council-sessions", seats: "council-ballots" } },
        { key: "blind", do: "channel.may_bring", with: { agents: ["ann"] } },
        { key: "failed-for", do: "fail", with: { message: "@review is blind, each seat answering in a channel kept to it, and `ann` works with no wall, and an agent with no wall is in no channel kept to its members. Give it a wall; or make the council open (`blind` = `no`)" } },
      ] },
    },
    {
      name: "set blind with a person's seat, it is refused before it asks anything of its agents",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann", "person:ada"], mode: "independent", outcome: "verdict", needed: 0, blind: "yes" },
        done: [
          { key: "seats", status: "ended", output: { seats: [{ kind: "agent", who: "ann" }, { kind: "person", who: "ada" }] } },
          { key: "channel", status: "ended", output: { id: "c1", name: "shop", project: "shop" } },
          { key: "join", status: "ended", output: { called: "review" } },
          { key: "room", status: "ended", output: { id: "c2", name: "shop-review-room" } },
          { key: "sessions-table", status: "ended", output: {} },
          { key: "ballots-table", status: "ended", output: {} },
          { key: "carried", status: "ended", output: { carried: true } },
        ],
      },
      answer: { do: [
        { key: "seats", do: "council.seated", with: { seats: ["agent:ann", "person:ada"], mode: "independent", outcome: "verdict", needed: 0 } },
        { key: "channel", do: "channel.ensure", with: { name: "shop" } },
        { key: "join", do: "channel.join", with: { channel: "c1", name: "review", kind: "council" } },
        { key: "room", do: "channel.ensure", with: { name: "shop-review-room", topic: "Where the seats of @review in #shop answer, a ballot each.", project: "shop" } },
        { key: "sessions-table", do: "collection.ensure", with: keptSessionsTable("shop") },
        { key: "ballots-table", do: "collection.ensure", with: ballotsTable("shop") },
        { key: "carried", do: "council.carried", with: { project: "shop", council: "review", sessions: "council-sessions", seats: "council-ballots" } },
        { key: "failed-for", do: "fail", with: { message: "@review is blind, each seat answering in a channel kept to it, and a person cannot sit blind yet (@ada): take their seat away, or make the council open (`blind` = `no`)" } },
      ] },
    },
    {
      name: "when blind, a session is handed so",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, turns: 6, within: "", waits: "1d" },
        kept: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }], room: { id: "c2", name: "shop-review-room" }, ballots: true, blind: true,
          tables: { project: "shop", sessions: "council-sessions", seats: "council-ballots", view: "@review" } },
        heard: { data: { channel: "c1", channel_name: "shop", project: "shop", id: "m1", mentions: ["review"], author: "user:u1", author_kind: "user", author_name: "Ada", body: "@review look at shop-12" } },
        done: [],
      },
      answer: { do: [{ key: "session", do: "start", with: { blueprint: "std/council-session", as: "council-review-m1", with: {
        channel: "c1", channel_name: "shop", root: "m1", asked: "@review look at shop-12", asker: "user:u1", asker_name: "Ada",
        council: "review", seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict",
        needed: 0, yes: "approve", no: "reject", scale: 10, turns: 6, within: "", waits: "1d",
        project: "shop", sessions: "council-sessions", seats_table: "council-ballots", room: "c2", room_name: "shop-review-room", ballots: true, blind: true,
      } } }] },
    },
    {
      name: "applied by somebody who does not hold private:councils, it says what applying it takes",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0 },
        done: [
          { key: "seats", status: "ended", output: { seats: [{ kind: "agent", who: "ann" }] } },
          { key: "channel", status: "ended", output: { id: "c1", name: "shop", project: "shop" } },
          { key: "join", status: "ended", output: { called: "review" } },
          { key: "room", status: "ended", output: { id: "c2", name: "shop-review-room" } },
          { key: "sessions-table", status: "failed", why: "you do not hold `private:councils`" },
        ],
      },
      answer: { do: [
        { key: "seats", do: "council.seated", with: { seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0 } },
        { key: "channel", do: "channel.ensure", with: { name: "shop" } },
        { key: "join", do: "channel.join", with: { channel: "c1", name: "review", kind: "council" } },
        { key: "room", do: "channel.ensure", with: { name: "shop-review-room", topic: "Where the seats of @review in #shop answer, a ballot each.", project: "shop" } },
        { key: "sessions-table", do: "collection.ensure", with: keptSessionsTable("shop") },
        { key: "failed-for", do: "fail", with: { message: "@review keeps its sessions and ballots in two tables of shop kept to whoever holds `private:councils` (Council sessions and Ballots), which whoever applies it must hold: you do not hold `private:councils`" } },
      ] },
    },
    {
      name: "with its ballots kept private, a session is handed them and asked to keep ballots",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, turns: 6, within: "", waits: "1d" },
        kept: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }], room: { id: "c2", name: "shop-review-room" }, ballots: true,
          tables: { project: "shop", sessions: "council-sessions", seats: "council-ballots", view: "@review" } },
        heard: { data: { channel: "c1", channel_name: "shop", project: "shop", id: "m1", mentions: ["review"], author: "user:u1", author_kind: "user", author_name: "Ada", body: "@review look at shop-12" } },
        done: [],
      },
      answer: { do: [{ key: "session", do: "start", with: { blueprint: "std/council-session", as: "council-review-m1", with: {
        channel: "c1", channel_name: "shop", root: "m1", asked: "@review look at shop-12", asker: "user:u1", asker_name: "Ada",
        council: "review", seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict",
        needed: 0, yes: "approve", no: "reject", scale: 10, turns: 6, within: "", waits: "1d",
        project: "shop", sessions: "council-sessions", seats_table: "council-ballots", room: "c2", room_name: "shop-review-room", ballots: true,
      } } }] },
    },
    {
      name: "a council applied before it kept tables declares its project's tables of councils as it is next asked",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann"], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, turns: 6, within: "", waits: "1d" },
        kept: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }] },
        heard: { data: { channel: "c1", channel_name: "shop", project: "shop", id: "m1", mentions: ["review"], author: "user:u1", author_kind: "user", author_name: "Ada", body: "@review look" } },
        done: [],
      },
      answer: { do: [{ key: "sessions-table", do: "collection.ensure", with: sessionsTable("shop") }] },
    },
    {
      name: "a council that kept tables of its own carries them into its project's tables of councils as the daemon starts",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann"] },
        kept: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }], tables: { project: "shop", sessions: "shop-review-sessions", seats: "shop-review-seats" } },
        heard: { topic: "system.started", data: {} },
        done: [{ key: "sessions-table", status: "ended", output: {} }, { key: "seats-table", status: "ended", output: {} }],
      },
      answer: { do: [
        { key: "sessions-table", do: "collection.ensure", with: sessionsTable("shop") },
        { key: "seats-table", do: "collection.ensure", with: seatsTable("shop") },
        { key: "carried", do: "council.carried", with: { project: "shop", council: "review", sessions: "review-councils", seats: "review-council-seats",
          from_sessions: "shop-review-sessions", from_seats: "shop-review-seats" } },
      ] },
    },
    {
      name: "carried, it keeps its sessions in its project's tables of councils from then on",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann"] },
        kept: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }], tables: { project: "shop", sessions: "shop-review-sessions", seats: "shop-review-seats" } },
        heard: { topic: "system.started", data: {} },
        done: [{ key: "sessions-table", status: "ended", output: {} }, { key: "seats-table", status: "ended", output: {} },
          { key: "carried", status: "ended", output: { carried: true, sessions: 3, seats: 6 } }],
      },
      answer: { do: [
        { key: "sessions-table", do: "collection.ensure", with: sessionsTable("shop") },
        { key: "seats-table", do: "collection.ensure", with: seatsTable("shop") },
        { key: "carried", do: "council.carried", with: { project: "shop", council: "review", sessions: "review-councils", seats: "review-council-seats",
          from_sessions: "shop-review-sessions", from_seats: "shop-review-seats" } },
        { key: "tables", do: "set", with: { tables: { project: "shop", sessions: "review-councils", seats: "review-council-seats", view: "@review" } } },
      ] },
    },
    {
      name: "while one of its sessions is under way it keeps the tables it had, and carries them another time",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann"] },
        kept: { channel: "c1", called: "review", seats: [{ kind: "agent", who: "ann" }], tables: { project: "shop", sessions: "shop-review-sessions", seats: "shop-review-seats" } },
        heard: { topic: "system.started", data: {} },
        done: [{ key: "sessions-table", status: "ended", output: {} }, { key: "seats-table", status: "ended", output: {} },
          { key: "carried", status: "ended", output: { carried: false, under_way: 1 } }],
      },
      answer: { end: "on" },
    },
    {
      name: "one whose tables are its project's tables of councils does nothing as the daemon starts",
      view: {
        about: { channel: "shop", name: "review", seats: ["agent:ann"] },
        kept: { channel: "c1", called: "review", tables: { project: "shop", sessions: "review-councils", seats: "review-council-seats", view: "@review" } },
        heard: { topic: "system.started", data: {} },
        done: [],
      },
      answer: { end: "on" },
    },
  ],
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
  table.description = "Each time a council of the project was asked: which, what, by whom, about what and which round of it, and what its seats came to. Kept to whoever holds private:councils.";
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
  return { project: project, sessions: KEPT_SESSIONS, seats: BALLOTS, view: "@" + called };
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
  if (about.mode === "discuss") return { why: "a council that talks it over first is open until blind seats can talk: answer each for itself (`mode` = `independent`), or " + OPEN };
  if (!project) return { why: "#" + channel + " is no project's, whose seat channels would be of none: " + OPEN };
  var agents = seated.filter(function (seat) { return seat.kind === "agent"; }).map(function (seat) { return seat.who; });
  if (!agents.length) return { why: "it has no agent's seat to keep apart: " + OPEN };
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
      if (askers.length) setting.askers = askers;
      // What `blind` says is read first: a word it does not know is said before anything is made.
      var blind = blindOf(about.blind);
      if (!blind) {
        s.decided.push({ key: "failed-for", do: "fail", with: { message: "`blind` is `yes`, `no`, or empty for its usual (blind where every seat can be kept apart); `" + about.blind + "` is none of them" } });
        throw WAIT;
      }
      var seats = s.need("seats", "council.seated", setting);
      var channel = s.need("channel", "channel.ensure", { name: about.channel });
      var join = s.need("join", "channel.join", { channel: channel.id, name: about.name, kind: "council" });
      var project = channel.project || (view.instance || {}).project || "";
      var room = s.need("room", "channel.ensure", roomOf(channel, join.called, project));
      // Applied, its sessions and ballots are kept private (version 7).
      var tables = project ? privately(s, project, join.called) : null;
      var remembered = { channel: channel.id, called: join.called, seats: seats.seats, tables: tables, room: { id: room.id, name: room.name }, ballots: true };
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
    if (data.channel !== kept.channel || !named || (data.author_kind !== "user" && !listed && !vouched)) return { end: "on" };
    // Applied before it kept tables, it declares them now, where its channel is a project's; and what it kept in
    // tables of its own before is carried into its project's tables of councils, where no session of it is under way.
    var tables = kept.tables || null;
    var project = tables && tables.project ? tables.project : data.project;
    if (!current(tables) && project) {
      var now = declared(s, "", project, kept.called, tables);
      if (now !== tables) s.need("tables", "set", { tables: now });
      tables = now;
    }
    var session = {
      blueprint: "std/council-session",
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
    s.need("session", "start", session);
    return { end: "on" };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
