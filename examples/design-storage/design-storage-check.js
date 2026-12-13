// Whether a design document, said as the files of the program's own
// library, checks as the program checks a write (the design-storage
// experiment, session 7): `design.check` over every file, ending with its
// verdict.
//
//   mw blueprint load examples/design-storage/design-storage-check.js
//   mw api POST /api/apply --body - <<< '{"blueprint": "design-storage-check", "project": "<project>",
//     "wait": true, "params": {"project": "<project>", "files": [{"path": "design/tokens.json", "text": "..."}]}}'

var meta = {
  name: "design-storage-check",
  takes: [
    { name: "project", kind: "text", sentence: "The project whose library they are laid over." },
    { name: "files", kind: "list", sentence: "Each file: its `path` in the library and its `text`." },
  ],
  does: ["design.check"],
  holds: ["projects"],
  ends: ["done"],
  cases: [
    {
      name: "the files are checked together",
      view: { about: { project: "shop", files: [{ path: "design/tokens.json", text: "{}" }] }, done: [] },
      answer: { do: [{ key: "check", do: "design.check", with: { project: "shop", files: [{ path: "design/tokens.json", text: "{}" }] } }] },
    },
    {
      name: "it ends with what the check said",
      view: {
        about: { project: "shop", files: [] },
        done: [{ key: "check", do: "design.check", status: "ended", output: { ok: false, path: "design/screens/a.json", why: "No." } }],
      },
      answer: { end: "done", said: { ok: false, path: "design/screens/a.json", why: "No." } },
    },
  ],
};

function next(view) {
  var about = view.about;
  var decided = [{ key: "check", do: "design.check", with: { project: about.project, files: about.files } }];
  var check = (view.done || []).filter(function (one) { return one.key === "check"; })[0];
  if (!check || check.status === "in hand") return { do: decided };
  if (check.status === "failed") return { do: decided.concat([{ key: "check-failed", do: "fail", with: { message: "the files could not be checked: " + check.why } }]) };
  var out = check.output || {};
  return { end: "done", said: { ok: out.ok === true, path: out.path || "", why: out.why || "" } };
}
