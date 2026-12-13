// Lands a change of a design document that spans several files, one file a
// step, as one run (the design-storage experiment, sessions 5a and 5b).
//
// What each file becomes is written first beside it, in a staging folder
// of the project (`from`); this run puts each in place in order. Under
// the program's own library (`via: "land"`) a file goes through
// `design.land`, so it is checked as the file route checks a write,
// merged by node id over what a person did meanwhile, and kept in the
// design's history as its own change, through this run. Anywhere else
// (`via: "write"`) it is `fs.write`, a step of the run.
//
// Each file is its own step, so a factory stopped part way takes the run
// up where it was: what was written is not written again. `pause_after`
// stops it after so many files until `go` is said, which is how the
// experiment stops the daemon at a known point. `intent`, where it is
// given, is a file the experiment wrote before the run (the files staged
// and that they are one change); it is marked done as the last step,
// which is the experiment's stand-in for a change that lands all or
// nothing: a reader that finds an intent not done reads the staged files.
//
//   mw blueprint load examples/design-storage/design-storage-land.js
//   mw apply design-storage-land --project <project> --param project=<project> \
//     --param 'files=[{"path": "design/screens/home.json", "from": ".pending/r1/design/screens/home.json"}]'

var meta = {
  name: "design-storage-land",
  takes: [
    { name: "project", kind: "text", sentence: "The project whose files are changed." },
    { name: "files", kind: "list", sentence: "Each file: its `path`, and `from`, the staged file it becomes." },
    { name: "via", kind: "text", default: "write", sentence: "`land` for a file of the design library (checked, merged by node, kept in its history); `write` for any other." },
    { name: "pause_after", kind: "number", default: 0, sentence: "After this many files, wait for `go` to be said; 0 never waits." },
    { name: "go", kind: "text", default: "design-storage.go", sentence: "The topic said when a run that waits may go on." },
    { name: "intent", kind: "text", default: "", sentence: "A file marked done once every file is in place; none if empty." },
  ],
  does: ["fs.read", "fs.write", "design.land"],
  holds: ["projects"],
  ends: ["done"],
  cases: [
    {
      name: "a file of the library is read where it is staged and where it goes, then landed",
      view: {
        about: { project: "shop", files: [{ path: "design/screens/a.json", from: ".pending/r/a.json" }], via: "land", pause_after: 0, go: "design-storage.go", intent: "" },
        done: [
          { key: "staged-0", do: "fs.read", status: "ended", output: { content: "{\"new\": 1}", exists: true } },
          { key: "now-0", do: "fs.read", status: "ended", output: { content: "{\"old\": 1}", exists: true } },
        ],
      },
      answer: { do: [
        { key: "staged-0", do: "fs.read", with: { project: "shop", path: ".pending/r/a.json" } },
        { key: "now-0", do: "fs.read", with: { project: "shop", path: "design/screens/a.json", missing_ok: true } },
        { key: "put-0", do: "design.land", with: { project: "shop", files: [{ path: "design/screens/a.json", before: "{\"old\": 1}", after: "{\"new\": 1}" }] } },
      ] },
    },
    {
      name: "after the files it is to pause after, it waits for go before the next",
      view: {
        about: { project: "shop", files: [{ path: "a.json", from: "s/a.json" }, { path: "b.json", from: "s/b.json" }], via: "write", pause_after: 1, go: "design-storage.go", intent: "" },
        done: [
          { key: "staged-0", do: "fs.read", status: "ended", output: { content: "A", exists: true } },
          { key: "put-0", do: "fs.write", status: "ended", output: { path: "a.json" } },
        ],
      },
      answer: { do: [
        { key: "staged-0", do: "fs.read", with: { project: "shop", path: "s/a.json" } },
        { key: "put-0", do: "fs.write", with: { project: "shop", path: "a.json", content: "A" } },
        { key: "pause", do: "wait", with: { event: "design-storage.go" } },
      ] },
    },
    {
      name: "every file in place, the intent is marked done and it ends",
      view: {
        about: { project: "shop", files: [{ path: "a.json", from: "s/a.json" }], via: "write", pause_after: 0, go: "design-storage.go", intent: "s.json" },
        done: [
          { key: "staged-0", do: "fs.read", status: "ended", output: { content: "A", exists: true } },
          { key: "put-0", do: "fs.write", status: "ended", output: { path: "a.json" } },
          { key: "intent", do: "fs.write", status: "ended", output: { path: "s.json" } },
        ],
      },
      answer: { end: "done", said: { files: 1, via: "write" } },
    },
  ],
};

function found(view, key) {
  return (view.done || []).filter(function (one) { return one.key === key; })[0];
}

// Each decided again in every answer; the next only once the one before has ended.
function needed(view, decided, decision) {
  decided.push(decision);
  var one = found(view, decision.key);
  if (!one || one.status === "in hand") return null;
  return one;
}

function failed(decided, key, why) {
  return { do: decided.concat([{ key: key + "-failed", do: "fail", with: { message: why } }]) };
}

function next(view) {
  var about = view.about;
  var files = about.files || [];
  var decided = [];
  for (var i = 0; i < files.length; i++) {
    var file = files[i];
    var staged = needed(view, decided, { key: "staged-" + i, do: "fs.read", with: { project: about.project, path: file.from } });
    if (!staged) return { do: decided };
    if (staged.status === "failed") return failed(decided, "staged-" + i, "the staged file " + file.from + " could not be read: " + staged.why);
    var content = (staged.output || {}).content;
    var put;
    if (about.via === "land") {
      var now = needed(view, decided, { key: "now-" + i, do: "fs.read", with: { project: about.project, path: file.path, missing_ok: true } });
      if (!now) return { do: decided };
      var before = now.output && now.output.exists ? now.output.content : null;
      put = needed(view, decided, { key: "put-" + i, do: "design.land", with: { project: about.project, files: [{ path: file.path, before: before, after: content }] } });
      if (!put) return { do: decided };
      if (put.status === "failed" || (put.output && put.output.ok === false)) {
        return failed(decided, "put-" + i, file.path + " was not landed: " + (put.why || (put.output || {}).why));
      }
    } else {
      put = needed(view, decided, { key: "put-" + i, do: "fs.write", with: { project: about.project, path: file.path, content: content } });
      if (!put) return { do: decided };
      if (put.status === "failed") return failed(decided, "put-" + i, file.path + " was not written: " + put.why);
    }
    if (about.pause_after > 0 && i + 1 === about.pause_after && i + 1 < files.length) {
      var paused = needed(view, decided, { key: "pause", do: "wait", with: { event: about.go } });
      if (!paused) return { do: decided };
    }
  }
  if (about.intent) {
    var marked = needed(view, decided, { key: "intent", do: "fs.write", with: { project: about.project, path: about.intent, content: "{\"done\": true}\n" } });
    if (!marked) return { do: decided };
  }
  return { end: "done", said: { files: files.length, via: about.via } };
}
