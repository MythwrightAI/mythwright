// A session's captain (`council-session.js`, version 9; card 1076, P6): whoever its council names as its `reporter`
// (`agent:<name>`), asked once the last question has closed, handed every ballot of the session, to word the report
// for whoever asked. It does not vote and cannot change the count: what it writes is said under the count, marked as
// its own, and pushback is welcome there. Put after that text as it ships (`behaviours::SCRIPTS`); what it names
// (`seatChannel`, `quoted`, `blindly`, `or`, …) is that text's.

// The agent a session's reporter names, where it is a captain; nothing where it is the bot.
function captainOf(about) {
  var said = String(or(about.reporter, "")).trim();
  return said.indexOf("agent:") === 0 && said.length > "agent:".length ? said.slice("agent:".length) : "";
}

// Every ballot of the session as the captain is handed it: each question's count, then each seat by its name, or by
// its number where `captain_sees = numbered`, with its word and the whole of why.
function handedBallots(about, asked) {
  var numbered = about.captain_sees === "numbered";
  var lines = function (said, tally) {
    return said.map(function (one, at) {
      var word = or((tally.decisions || [])[at], one.decision);
      var who = numbered ? "Seat " + (at + 1) : one.by;
      return "- " + who + (word !== "" ? " (" + word + ")" : "") + ": " + String(or(one.words, "")).split("\n").join("\n  ");
    }).join("\n");
  };
  return asked.map(function (one, at) {
    var head = asked.length > 1 ? "Question " + (at + 1) + ": " : "";
    var chose = one.chose ? "Whether to talk it over first: " + one.chose.tally.says + "\n" + lines(one.chose.said, one.chose.tally) + "\n\n" : "";
    return chose + head + one.tally.says + "\n" + lines(one.said, one.tally);
  }).join("\n\n");
}

// The captain's turn, where the session has one: `{ by, words }` once it wrote, `{ by, why }` where it could not,
// nothing while it is asked, and `{}` where the bot reports. Asked in a thread of the room, or blind in a channel
// kept to it and whoever applied the council, under a message the channel's bot says there.
function captained(s, about, asked, tally) {
  var who = captainOf(about);
  if (!who) return {};
  var into = about.room;
  if (blindly(about)) {
    into = seatChannel(s, about, { kind: "agent", who: who }, "captain");
    if (!into) return null;
    if (into.why) return { by: who, why: into.why };
  }
  if (!into) return { by: who, why: "its council has no room to ask it in" };
  var handed = s.decide("captain-ballot", "channel.post", { channel: into,
    body: "For the captain, " + who + ": every ballot of what " + about.council + " in #" + about.channel_name + " was asked by " +
      about.asker_name + ", to report what it came to. It does not vote.\n\n" + quoted(about.asked) });
  if (!handed) return null;
  if (handed.status === "failed") return { by: who, why: "its ballot could not be handed: " + or(handed.why, "") };
  var id = (handed.output || {}).id;
  var asks = s.decide("captain-asks", "text.put", { parts: [{ from: "council/captain.md", with: {
    council: about.council, channel: about.channel_name, asker: about.asker_name, asked: about.asked, came: tally.says,
    ballots: handedBallots(about, asked),
  } }] });
  if (!asks) return null;
  if (asks.status === "failed") return { by: who, why: "what it is asked could not be put together: " + or(asks.why, "") };
  var turn = s.decide("captain", "agent.task", {
    slot: who, channel: into, thread: "thread:" + id, prompt: (asks.output || {}).text,
    asking: about.root + ":captain", within: or(about.within, ""),
  });
  if (!turn) return null;
  var out = turn.output || {};
  if (turn.status === "failed") return { by: who, why: or(turn.why, "its turn failed") };
  if (out.cut) return { by: who, why: "its time ran out" };
  if (out.available === false) return { by: who, why: "it was not there to ask" };
  var words = String(or(out.reply, "")).trim();
  return words ? { by: who, words: words } : { by: who, why: "it said nothing" };
}

// What the captain's turn adds under the count in the asking thread: its words, marked as its own, or one line of why
// it wrote nothing.
function captainSaid(captain) {
  if (!captain.by) return "";
  if (captain.words) return "\n\nFrom the captain, " + captain.by + " (its own words; the count above is the council's):\n\n" + captain.words;
  return "\n\nThe captain, " + captain.by + ", wrote nothing: " + captain.why + ".";
}
