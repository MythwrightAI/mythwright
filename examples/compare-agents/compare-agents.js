// Two agents, one piece of work.
//
// The same work is put on the board twice, as card A and card B, and each
// is given to a different agent for one round of work, at the same time,
// in a place of its own. What is measured under each round carries its
// variant, so Measurements can put the two side by side ("Compare by:
// variant"): how long each took, how many turns, what failed. Which did
// better is left to whoever reads the two cards and the numbers.
//
// Each card is worked once, by the round that ships (`std/lane-round`),
// and is then in review like any other. Neither is a card of the
// project's fleet: sent back, it waits where it is put until somebody
// makes it ready, and is the fleet's from then.
//
// Load it, and start it in a project that has a board and both agents:
//
//   mw blueprint load examples/compare-agents/compare-agents.js
//   mw apply compare-agents --project <project> \
//     --param project=<project> --param title="Add a README section" \
//     --param agent_a=<one agent> --param agent_b=<another>

var meta = {
  name: "compare-agents",
  takes: [
    { name: "project", kind: "text", sentence: "The project whose board the two cards are put on." },
    { name: "title", kind: "text", sentence: "What is to be done." },
    { name: "body", kind: "text", default: "", sentence: "The details, the same for both." },
    { name: "agent_a", kind: "text", sentence: "The agent that takes card A." },
    { name: "agent_b", kind: "text", sentence: "The agent that takes card B." },
    { name: "channel", kind: "text", default: "", sentence: "Where each says what it did; nowhere if empty." },
  ],
  does: ["board.add"],
  holds: ["board", "channels", "agents", "shell", "blueprints"],
  ends: ["done"],
  cases: [
    {
      name: "both cards first, then both rounds at once, each measured as its variant",
      view: {
        about: { project: "shop", title: "Add a cart", body: "", agent_a: "w1", agent_b: "w2", channel: "" },
        done: [
          { key: "card-a", do: "board.add", status: "ended", output: { id: "shop-1", status: "backlog" } },
          { key: "card-b", do: "board.add", status: "ended", output: { id: "shop-2", status: "backlog" } },
        ],
      },
      answer: { do: [
        { key: "card-a", do: "board.add", with: { project: "shop", title: "Add a cart (A: w1)", body: "", labels: ["experiment", "a"] }, must: true },
        { key: "card-b", do: "board.add", with: { project: "shop", title: "Add a cart (B: w2)", body: "", labels: ["experiment", "b"] }, must: true },
        { key: "a", do: "call", with: { blueprint: "std/lane-round", as: "round-shop-1", with: {
          project: "shop", item: "shop-1", agent: "w1", from: "backlog", channel: "",
        } }, labels: { experiment: "add-a-cart", variant: "a" }, must: true },
        { key: "b", do: "call", with: { blueprint: "std/lane-round", as: "round-shop-2", with: {
          project: "shop", item: "shop-2", agent: "w2", from: "backlog", channel: "",
        } }, labels: { experiment: "add-a-cart", variant: "b" }, must: true },
      ] },
    },
  ],
};

// A title as a word of letters, digits and dashes: what the two are
// measured under, as one experiment.
function slug(text) {
  return String(text).toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "");
}

function found(view, key) {
  return (view.done || []).filter(function (one) { return one.key === key; })[0];
}

function ended(one) {
  return one && one.status === "ended";
}

function next(view) {
  var about = view.about;
  var card = function (key, which, agent) {
    return { key: key, do: "board.add", with: {
      project: about.project, title: about.title + " (" + which.toUpperCase() + ": " + agent + ")",
      body: about.body, labels: ["experiment", which],
    }, must: true };
  };
  var decided = [card("card-a", "a", about.agent_a), card("card-b", "b", about.agent_b)];
  var a = found(view, "card-a"), b = found(view, "card-b");
  if (!ended(a) || !ended(b)) return { do: decided };
  // Each worked by its agent, beside the other: neither waits for the
  // other's round. Its card is taken from where it was added, the board's
  // first column, and not from where a stage of the fleet would take one.
  var round = function (key, which, added, agent) {
    return { key: key, do: "call", with: { blueprint: "std/lane-round", as: "round-" + added.output.id, with: {
      project: about.project, item: added.output.id, agent: agent, from: added.output.status, channel: about.channel,
    } }, labels: { experiment: slug(about.title), variant: which }, must: true };
  };
  decided.push(round("a", "a", a, about.agent_a), round("b", "b", b, about.agent_b));
  if (!ended(found(view, "a")) || !ended(found(view, "b"))) return { do: decided };
  return { end: "done", said: { a: a.output.id, b: b.output.id, experiment: slug(about.title) } };
}
