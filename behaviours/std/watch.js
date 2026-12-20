// std/watch: what happens to something is said somewhere, as it happens.
//
// What the blueprint of the same name did (`blueprints/std/watch.bp`,
// version 3), as a blueprint. It knows nothing of what it watches:
// anything that keeps a history can be watched. Each line written into
// that history is news the daemon tells of once, with the line in it; this
// hears that news and says the line in a channel. Nothing is looked for
// and nothing is read.
//
//   mw apply std/watch --param record=shop-12 --param channel=general --key watch-shop-12
//   mw apply std/watch --project shop --param collection=board --param channel=general
//
// Several watches are several instances: give each a `--key` of its own.
// Stopping the instance ends the watch.

var meta = {
  name: "std/watch",
  version: 4,
  description: "Says each line of something's history in a channel as it happens.",
  takes: [
    { name: "channel", label: "Channel", kind: "text", says: "Where it is said." },
    { name: "record", label: "Record", kind: "text", default: "", says: "The one thing to watch, by its id: a card's, say. Empty to watch every one of a kind." },
    { name: "collection", label: "Collection", kind: "text", default: "", says: "With no `record`: the kind to watch in this project, by the name its table was given (`board`). Empty for everything in the project that keeps a history." },
    { name: "name", label: "Name", kind: "text", default: "watch", says: "What it is called in the channel." },
    { name: "quiet", label: "Quiet", kind: "list", default: ["card.opened"], says: "News it does not pass on, by the topic of what happened. A card's own blueprint taking it up is said of every card the moment it is added, and tells a reader nothing the adding did not." },
  ],
  // What is watched is said as an address, so that a watch is woken for
  // what it watches: one thing by its id, whatever project this was
  // applied for, or none; or what happens in this project. A watch of one
  // thing is woken for its project's news too, and passes none of it on;
  // one of a kind hears nothing by an id, having none.
  hears: [
    { name: "one", on: "collection.history", scope: "fleet", where: { record: "${params.record}" } },
    { name: "kind", on: "collection.history", scope: "fleet", where: { project: "${ instance.project ?? '' }" } },
  ],
  does: ["channel.ensure", "channel.join", "channel.post", "channel.leave"],
  ends: ["on"],
  stops: [{ do: "channel.leave", with: { channel: "${params.channel}", name: "${params.name}" } }],
  cases: [
    {
      name: "says a line of the one thing it watches",
      view: { about: { channel: "general", record: "shop-1", collection: "", name: "watch", quiet: [] }, by: "one", heard: { data: { record: "shop-1", said: "moved", topic: "board.item.moved" } }, done: [] },
      answer: { do: [{ key: "say", do: "channel.post", with: { channel: "general", as: "watch", body: "shop-1: moved" } }] },
    },
    {
      name: "a watch of one thing passes its project's news by, its own thing's too",
      view: { about: { channel: "general", record: "shop-1", collection: "", name: "watch", quiet: [] }, by: "kind", heard: { data: { record: "shop-1", said: "moved", topic: "board.item.moved" } }, done: [] },
      answer: { end: "on" },
    },
    {
      name: "keeps quiet about what it was told to",
      view: { about: { channel: "general", record: "", collection: "", name: "watch", quiet: ["card.opened"] }, by: "kind", heard: { data: { record: "shop-2", said: "opened", topic: "card.opened", name: "board" } }, done: [] },
      answer: { end: "on" },
    },
  ],
};

var WAIT = {};

function need(view, decided, key, does, given) {
  decided.push({ key: key, do: does, with: given });
  var done = view.done || [];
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

// Whether a line heard is one this watch says: of the one thing it
// watches (heard by its id); or, heard in its project with no one thing to
// watch, of the kind it watches (or of any, where it was told none); and
// never what it was told to keep quiet about.
function says(view, about, data) {
  if ((about.quiet || []).indexOf(data.topic) >= 0) return false;
  if (view.by === "one") return true;
  return about.record === "" && (about.collection === "" || about.collection === data.name);
}

function next(view) {
  var decided = [];
  var about = view.about || {};
  try {
    if (!view.heard) {
      var channel = need(view, decided, "channel", "channel.ensure", { name: about.channel });
      need(view, decided, "join", "channel.join", { channel: channel.id, name: about.name });
      return { end: "on" };
    }
    var data = view.heard.data || {};
    if (!says(view, about, data)) return { end: "on" };
    need(view, decided, "say", "channel.post", {
      channel: about.channel,
      as: about.name,
      body: data.record + ": " + data.said,
    });
    return { end: "on" };
  } catch (e) {
    if (e === WAIT) return { do: decided };
    throw e;
  }
}
