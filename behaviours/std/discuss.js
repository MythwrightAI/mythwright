// std/discuss: a channel whose agents talk things over with each other in
// its threads, and bring a person in only for what a person must decide.
//
// What the blueprint of the same name did (`blueprints/std/discuss.bp`,
// version 1), as a blueprint: the channel offers its agents discussions as
// its settings say (`discussion.offer`), and each stretch of one, begun or
// taken up again after a person answered, is held by `std/discussion`,
// started under the same key the text started it under.
//
//   mw apply std/discuss --key discuss-design --param channel=design \
//       --param 'agents=["assistant: answers people", "architect: technical advice"]'

var meta = {
  name: "std/discuss",
  version: 2,
  description: "Lets a channel's agents talk things over with each other in its threads, bringing a person in only for what a person must decide.",
  takes: [
    { name: "channel", label: "Channel", kind: "text", says: "The channel, by its name or id." },
    { name: "agents", label: "Agents", kind: "list", default: [], says: "Who talk things over as equals, each `name: what it is for`, which the others are told." },
    { name: "lead", label: "Lead agent", kind: "text", default: "", says: "The agent a person talks to: what a person says naming no agent is its alone. None, if empty." },
    { name: "advisors", label: "Advisors", kind: "list", default: [], says: "Whom the lead consults, each `name: what it is for`: technical advice, confirming a plan." },
    { name: "on", label: "What starts a discussion", kind: "list", default: ["tagged", "plans", "asked"], says: "What begins a discussion: `tagged`, an agent names another; `plans`, an agent says what it answered is a plan; `asked`, a person asks two or more to discuss something." },
    { name: "turns", label: "Turns", kind: "number", default: 6, says: "How many turns agents take in one stretch before a person is asked: 1 to 20." },
    { name: "agreeing", label: "How to agree", choices: ["one", "all"], kind: "text", default: "one", says: "How a discussion is agreed: `one` agrees once everyone has spoken, or `all` agree." },
    { name: "tell_on", label: "When to notify", kind: "list", default: ["agree", "needs", "cap"], says: "Which endings the person is told of in their inbox: `agree`, `needs` a person, or the `cap` reached." },
  ],
  // A channel may be a project's or nobody's, whatever this was applied
  // for: so it hears the whole factory, and holds itself to its own.
  hears: [
    { name: "begun", on: "channel.discussion.begun", scope: "fleet" },
    { name: "resumed", on: "channel.discussion.resumed", scope: "fleet" },
  ],
  does: ["discussion.offer", "discussion.withdraw"],
  ends: ["on"],
  stops: [{ do: "discussion.withdraw", with: { channel: "${state.channel}" } }],
  cases: [
    {
      name: "offers what its settings say",
      view: { about: { channel: "design", agents: ["writer"], lead: "", advisors: [], on: ["tagged"], turns: 6, agreeing: "one", tell_on: ["agree"] }, done: [] },
      answer: { do: [{ key: "offer", do: "discussion.offer", with: { channel: "design", agents: ["writer"], lead: "", advisors: [], on: ["tagged"], turns: 6, agreeing: "one", tell_on: ["agree"] } }] },
    },
    {
      name: "passes by a discussion of another channel",
      view: { about: {}, kept: { channel: "c1" }, heard: { topic: "channel.discussion.begun", data: { channel: "c2" } }, done: [] },
      answer: { end: "on" },
    },
  ],
};

var WAIT = {};

// What has been decided so far, a step at a time: each decided again in
// every answer, and the next only once the one before it has ended.
function steps(view) {
  var decided = [];
  var done = view.done || [];
  function find(key) {
    for (var i = 0; i < done.length; i++) if (done[i].key === key) return done[i];
    return null;
  }
  return {
    decided: decided,
    need: function (key, does, given) {
      decided.push({ key: key, do: does, with: given });
      var one = find(key);
      if (!one || one.status === "in hand") throw WAIT;
      if (one.status === "failed") {
        decided.push({ key: "failed-for", do: "fail", with: { message: "step `" + key + "` failed: " + (one.why || "") } });
        throw WAIT;
      }
      return one.output || {};
    },
  };
}

function stretch(event, kept) {
  var data = event.data || {};
  return {
    channel: data.channel,
    channel_name: data.channel_name,
    root: data.root,
    stretch: data.stretch,
    agents: data.agents,
    spoken: data.spoken,
    first: data.first,
    settings: kept.settings,
  };
}

function next(view) {
  var s = steps(view);
  var about = view.about || {};
  var kept = view.kept || {};
  try {
    if (!view.heard) {
      var offer = s.need("offer", "discussion.offer", {
        channel: about.channel,
        agents: about.agents,
        lead: about.lead,
        advisors: about.advisors,
        on: about.on,
        turns: about.turns,
        agreeing: about.agreeing,
        tell_on: about.tell_on,
      });
      s.need("remember", "set", { channel: offer.channel, settings: offer.settings });
      return { end: "on" };
    }
    var data = view.heard.data || {};
    if (data.channel !== kept.channel) return { end: "on" };
    // The discussion is held in its thread, a stretch at a time; or a
    // person answered it, and it goes on in another stretch.
    s.need("stretch", "start", {
      blueprint: "std/discussion",
      as: "discussion-" + data.root + "-" + data.stretch,
      with: stretch(view.heard, kept),
    });
    return { end: "on" };
  } catch (e) {
    if (e === WAIT) return { do: s.decided };
    throw e;
  }
}
