// How a session of std/council talks it over (`council-session.js`, version 8 and before): whether to (`whether`,
// `asked`), what its discussion is (`discussionOf`), and the talk itself (`discussed`). Put after that text as it
// ships (`behaviours::SCRIPTS` joins the three into the one text a blueprint is); what it names (`seated`, `quoted`,
// `blindly`, `WAIT`, …) is that text's.

// The agents of the council talk it over in the thread, a turn at a time,
// until they agree or have had as many turns as it allows. Where it was
// talked over, and what each turn said there (version 8: what a blind seat's
// ballot carries; version 12, blind: the thread as it stood, a person's words with
// the turns'). A question after the first (version 8) talks it over under
// keys of its own (`q2-talk`, `q2-turn-1`, …), in a thread of its own.
function discussed(s, about, agents) {
  var pre = or(about._pre, "");
  var place = { channel: about.channel, thread: about.root };
  // With a room (version 4), in a thread of it the channel's bot opens, never in the asking thread.
  if (about.room) {
    var which = about._of > 1 ? " (question " + about._nth + " of " + about._of + ")" : "";
    var words = about._words ? "\n\n" + quoted(about._words) : "";
    var talk = s.need(pre + "talk", "channel.post", { channel: about.room, body: "Talking over what " + about.council + " in #" + about.channel_name +
      " was asked by " + about.asker_name + which + ", before each answers.\n\n" + quoted(about.asked) + words });
    place = { channel: about.room, thread: talk.id };
  }
  var settings = { agents: agents, turns: or(about.turns, 6), agreeing: "all" };
  var at = s.need(pre + "first", "discussion.next", { settings: settings, stretch: { agents: agents, spoken: [], first: "" } });
  var said = [];
  while (at.came === "turn") {
    var others = agents.filter(function (one) { return one !== at.slot; });
    var asks = s.need(pre + "talk-" + at.nth, "text.put", { parts: [{ from: "council/discuss.md", with: {
      council: about.council, channel: about.channel_name, others: listed(others), asker: about.asker_name,
      asked: about._words ? about.asked + "\n\n" + about._words : about.asked, nth: at.nth, turns: or(about.turns, 6),
    } }] });
    var turn = s.decide(pre + "turn-" + at.nth, "agent.task", {
      slot: at.slot, channel: place.channel, thread: "thread:" + place.thread, prompt: asks.text,
      options: ["reply", "agree"], asking: about.root + ":" + pre + "turn-" + at.nth, within: or(about.within, ""),
    });
    if (!turn) throw WAIT;
    // A turn that could not be taken says nothing, and the talk goes on.
    var word = turn.status === "ended" ? or((turn.output || {}).decision, "reply") : "reply";
    var reply = turn.status === "ended" ? or((turn.output || {}).reply, "") : "";
    if (reply) said.push(at.slot + ": " + reply);
    at = s.need(pre + "next-" + at.nth, "discussion.next", { settings: settings, stretch: at.then, slot: at.slot, decision: word });
  }
  // Blind, what each seat's vote carries is the room's thread as it stood once the talk ended (version 12): read
  // whole, so that what a person said there is carried too, not the turns' replies alone (11). Read once, a step.
  if (about.room && blindly(about)) {
    var read = s.decide(pre + "talk-read", "channel.thread", { channel: place.channel, message: place.thread });
    if (!read) throw WAIT;
    if (read.status === "ended") {
      said = ((read.output || {}).said || []).slice(1).map(function (one) { return or(one.name, one.author) + ": " + or(one.body, ""); });
    }
  }
  return { channel: place.channel, thread: place.thread, said: said };
}

// A question's discussion (version 8): what it says, else the session's, else what `mode` says (`discuss` is
// `always`), as a council of 9 or before hands it.
function discussionOf(about, question) {
  var said = (question || {}).discussion || about.discussion;
  if (said === "none" || said === "asked" || said === "always") return said;
  return about.mode === "discuss" ? "always" : "none";
}

// Whether to talk a question over (version 8, `asked`): a question like any, a verdict of `talk` or `alone` with
// its ballots, asked before it under keys of its own (`whether-…`, `q2-whether-…`); more than half `talk`, they do.
function whether(s, question, opened, kept, before) {
  var asked = {};
  for (var name in question) asked[name] = question[name];
  asked.outcome = "verdict";
  asked.yes = "talk";
  asked.no = "alone";
  asked.needed = 0;
  asked._pre = question._pre + "whether-";
  asked._whether = true;
  var mode = blindly(asked) ? { from: "council/blind.md" } : asked.room ? { from: "council/ballot.md", with: { room: asked.room_name } }
    : { from: "council/independent.md" };
  var asks = s.need(asked._pre + "asks", "text.put", { parts: [{ from: "council.md", with: {
    council: asked.council, channel: asked.channel_name, seats: (asked.seats || []).length, asker: asked.asker_name,
    asked: asked._words ? asked.asked + "\n\n" + asked._words : asked.asked,
    mode: [mode], how: [{ from: "council/whether.md", with: { room: or(asked.room_name, "") } }],
  } }] });
  var said = seated(s, asked, asks.text, opened, null, kept, before);
  var tally = s.need(asked._pre + "tally", "council.tally", { outcome: "verdict", seats: said, needed: 0, yes: "talk", no: "alone" });
  return { question: asked, said: said, tally: tally };
}
