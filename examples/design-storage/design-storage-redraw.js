// A token changed: draw again and export only what depends on it (the
// design-storage experiment, session 6).
//
// The first step asks what depends on the token, by running the
// experiment's own query in the project's folder (`ask`): from the graph
// where the layout keeps one, or every unit where it keeps none. Then one
// step a unit draws it, light and dark, and writes it out as HTML under
// `to`. What it costs is the run's steps and its time, which the
// experiment reads back from the run.
//
//   mw blueprint load examples/design-storage/design-storage-redraw.js
//   mw apply design-storage-redraw --project <project> --param entrant=C1 \
//     --param layout=layouts/C1 --param token=<token id> \
//     --param bench=<path to examples/design-storage/bench> --param node=<path to node>

var meta = {
  name: "design-storage-redraw",
  takes: [
    { name: "entrant", kind: "text", sentence: "Which layout the document is kept in: A, B, C1, C2 or C3." },
    { name: "layout", kind: "text", sentence: "Its folder in the project." },
    { name: "token", kind: "text", sentence: "The token that changed: its id, or under B its name." },
    { name: "ask", kind: "text", default: "graph", sentence: "`graph` asks the layout's graph; `all` draws every unit; `scan` reads every file for the token." },
    { name: "bench", kind: "text", sentence: "The experiment's folder of programs (`examples/design-storage/bench`)." },
    { name: "node", kind: "text", default: "node", sentence: "The program that runs them." },
    { name: "to", kind: "text", default: "exports", sentence: "Where what is drawn is written, in the project." },
  ],
  does: ["shell"],
  holds: ["shell"],
  ends: ["done"],
  cases: [
    {
      name: "it asks what depends on the token first",
      view: { about: { entrant: "C1", layout: "layouts/C1", token: "t1", ask: "graph", bench: "/b", node: "node", to: "exports" }, done: [] },
      answer: { do: [
        { key: "ask", do: "shell", with: { cmd: ["node", "/b/cli.mjs", "dependents", "--dir", "layouts/C1", "--entrant", "C1", "--token", "t1"] } },
      ] },
    },
    {
      name: "then a step draws each unit it was told, all at once",
      view: {
        about: { entrant: "C1", layout: "layouts/C1", token: "t1", ask: "graph", bench: "/b", node: "node", to: "exports" },
        done: [{ key: "ask", do: "shell", status: "ended", output: { code: 0, stdout: "{\"units\": [\"s1\", \"c2\"], \"visited\": 4, \"files_read\": 9}" } }],
      },
      answer: { do: [
        { key: "ask", do: "shell", with: { cmd: ["node", "/b/cli.mjs", "dependents", "--dir", "layouts/C1", "--entrant", "C1", "--token", "t1"] } },
        { key: "draw-s1", do: "shell", with: { cmd: ["node", "/b/cli.mjs", "draw", "--dir", "layouts/C1", "--entrant", "C1", "--unit", "s1", "--to", "exports/C1"] } },
        { key: "draw-c2", do: "shell", with: { cmd: ["node", "/b/cli.mjs", "draw", "--dir", "layouts/C1", "--entrant", "C1", "--unit", "c2", "--to", "exports/C1"] } },
      ] },
    },
    {
      name: "every unit drawn, it ends saying how many",
      view: {
        about: { entrant: "B", layout: "design", token: "color.accent", ask: "all", bench: "/b", node: "node", to: "exports" },
        done: [
          { key: "ask", do: "shell", status: "ended", output: { code: 0, stdout: "{\"units\": [\"home\"], \"visited\": 0, \"files_read\": 3}" } },
          { key: "draw-home", do: "shell", status: "ended", output: { code: 0, stdout: "{}" } },
        ],
      },
      answer: { end: "done", said: { drawn: 1, visited: 0, files_read: 3 } },
    },
  ],
};

function found(view, key) {
  return (view.done || []).filter(function (one) { return one.key === key; })[0];
}

// The last line of what a step printed, read as JSON.
function said(step) {
  var lines = String((step.output || {}).stdout || "").trim().split("\n");
  try { return JSON.parse(lines[lines.length - 1]); } catch (e) { return null; }
}

function next(view) {
  var about = view.about;
  var cli = about.bench + "/cli.mjs";
  var asking = ["dependents", "--dir", about.layout, "--entrant", about.entrant, "--token", about.token];
  if (about.ask === "all") asking.push("--all");
  if (about.ask === "scan") asking.push("--scan");
  var decided = [{ key: "ask", do: "shell", with: { cmd: [about.node, cli].concat(asking) } }];
  var asked = found(view, "ask");
  if (!asked || asked.status === "in hand") return { do: decided };
  if (asked.status === "failed") return { do: decided.concat([{ key: "ask-failed", do: "fail", with: { message: "what depends on the token could not be asked: " + asked.why } }]) };
  var answer = said(asked);
  if (!answer) return { do: decided.concat([{ key: "ask-unread", do: "fail", with: { message: "the question about the token printed no line of JSON" } }]) };
  // At most `ahead` draws in hand at once: the runner holds 16 decisions in hand, the question among them.
  var ahead = 12;
  var waiting = 0;
  for (var i = 0; i < answer.units.length; i++) {
    var unit = answer.units[i];
    var key = "draw-" + unit;
    var drawn = found(view, key);
    if ((!drawn || drawn.status === "in hand") && waiting >= ahead) break;
    decided.push({ key: key, do: "shell", with: { cmd: [about.node, cli, "draw", "--dir", about.layout, "--entrant", about.entrant, "--unit", unit, "--to", about.to + "/" + about.entrant] } });
    if (!drawn || drawn.status === "in hand") waiting++;
    else if (drawn.status === "failed") return { do: decided.concat([{ key: key + "-failed", do: "fail", with: { message: unit + " was not drawn: " + drawn.why } }]) };
  }
  if (waiting) return { do: decided };
  return { end: "done", said: { drawn: answer.units.length, visited: answer.visited, files_read: answer.files_read } };
}
