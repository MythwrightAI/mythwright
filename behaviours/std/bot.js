// std/bot: something in a channel that answers when it is spoken to, with
// no model behind it. It answers with whatever a command prints, or says
// back what was said when it is given none.
//
// What the blueprint of the same name did (`blueprints/std/bot.bp`,
// version 3), as a blueprint. A bot of your own is any blueprint that
// joins a channel, hears `channel.message`, and posts `as`
// its name.
//
//   mw apply std/bot --param channel=general --param name=uptime --param run=uptime
//
// and then, in #general:  @uptime how are we doing?
//
// What was said reaches the command in its environment and never in the
// command itself, so nothing anyone writes in a channel is run. The command
// is yours, and is run by the shell of the system the daemon is on.

var meta = {
  name: "std/bot",
  version: 4,
  description: "A member of a channel that answers when it is spoken to, with what a command prints or what was said, and no model behind it.",
  takes: [
    { name: "channel", label: "Channel", kind: "text", says: "The channel it takes part in." },
    { name: "name", label: "Name", kind: "text", default: "bot", says: "What it is called. People address it as @name." },
    { name: "run", label: "Command", kind: "text", default: "", says: "A command, run each time the bot is mentioned. It is given the message as $MESSAGE and who wrote it as $AUTHOR; what it prints is the answer. With none, the bot says back what was said." },
  ],
  // A channel may be a project's or nobody's, and a bot is put in one
  // whatever project it was itself applied for: so it hears the whole
  // factory, and holds itself to its own channel.
  hears: [{ name: "mentioned", on: "channel.message", scope: "fleet" }],
  does: ["channel.ensure", "channel.join", "shell", "channel.answer", "channel.post", "channel.leave"],
  ends: ["on"],
  stops: [{ do: "channel.leave", with: { channel: "${params.channel}", name: "${params.name}" } }],
  cases: [
    {
      name: "passes by a message that does not name it",
      view: { about: { run: "" }, kept: { channel: "c1", called: "bot" }, heard: { data: { channel: "c1", mentions: [], author_kind: "person" } }, done: [] },
      answer: { end: "on" },
    },
    {
      name: "never answers a bot",
      view: { about: { run: "" }, kept: { channel: "c1", called: "bot" }, heard: { data: { channel: "c1", mentions: ["bot"], author_kind: "bot" } }, done: [] },
      answer: { end: "on" },
    },
    {
      name: "with no command, says back what was said",
      view: { about: { run: "" }, kept: { channel: "c1", called: "bot" }, heard: { data: { channel: "c1", mentions: ["bot"], author_kind: "person", body: "hi" } }, done: [] },
      answer: { do: [{ key: "words", do: "channel.answer", with: { said: "hi", skipped: true, ok: false, printed: "", error: "" } }] },
    },
  ],
};

var WAIT = {};

function steps(view) {
  var decided = [];
  var done = view.done || [];
  function find(key) {
    for (var i = 0; i < done.length; i++) if (done[i].key === key) return done[i];
    return null;
  }
  return {
    decided: decided,
    // What it came to, ended or failed, once it has.
    step: function (key, does, given) {
      decided.push({ key: key, do: does, with: given });
      var one = find(key);
      if (!one || one.status === "in hand") throw WAIT;
      return one;
    },
    need: function (key, does, given) {
      var one = this.step(key, does, given);
      if (one.status === "failed") {
        decided.push({ key: "failed-for", do: "fail", with: { message: "step `" + key + "` failed: " + (one.why || "") } });
        throw WAIT;
      }
      return one.output || {};
    },
  };
}

function or(value, otherwise) {
  return value === undefined || value === null ? otherwise : value;
}

function next(view) {
  var s = steps(view);
  var about = view.about || {};
  var kept = view.kept || {};
  try {
    if (!view.heard) {
      var channel = s.need("channel", "channel.ensure", { name: about.channel });
      var join = s.need("join", "channel.join", { channel: channel.id, name: about.name });
      s.need("remember", "set", { channel: channel.id, called: join.called });
      return { end: "on" };
    }
    var data = view.heard.data || {};
    // Only where it is, only when it is named, and never by a bot: two
    // bots that answered each other would never stop.
    var named = (data.mentions || []).indexOf(kept.called) >= 0;
    if (data.channel !== kept.channel || !named || data.author_kind === "bot") return { end: "on" };
    var answer = null;
    if (about.run !== "") {
      answer = s.step("answer", "shell", {
        run: about.run,
        env: { MESSAGE: data.body, AUTHOR: data.author_name, CHANNEL: data.channel_name },
      });
    }
    // What it says back. With no command, what was said; with one, what it
    // printed, or that it printed nothing, or why it could not answer.
    var ran = answer !== null && answer.status === "ended";
    var words = s.need("words", "channel.answer", {
      said: data.body,
      skipped: answer === null,
      ok: ran,
      printed: ran ? or((answer.output || {}).stdout, "") : "",
      error: answer !== null && !ran ? or(answer.why, "") : "",
    });
    s.need("say", "channel.post", {
      channel: kept.channel,
      as: about.name,
      reply_to: data.id,
      // Asked in a thread, it answers there.
      thread: or(data.thread, ""),
      body: words.says,
    });
    return { end: "on" };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
