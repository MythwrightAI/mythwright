// notion-pages/pages-timer: asks Notion once a minute which pages of the
// database were edited last, for a factory that Notion cannot reach, and
// has `notion-pages/pages` look when any were. It is started by that where
// it was applied with `timer`, and stopped by it where it was not.
//
// What the blueprint of the same name did (version 1, in the manifest), as
// a blueprint: the asking is the runner's, on a timer, and what it hears
// when the answer is another is said to what keeps the pages in step.

var meta = {
  name: "notion-pages/pages-timer",
  version: "5",
  description: "Asks Notion once a minute which pages of the database were edited, for a factory Notion cannot reach, and has the pages blueprint look when any were.",
  takes: [
    { name: "database", label: "Database", kind: "text", sentence: "The id of the database." },
    { name: "key", label: "Secret name", kind: "text", sentence: "A secret the factory keeps that the program acts as in Notion." },
  ],
  env: { NOTION_KEY: { secret: "${params.key}" } },
  hears: [
    { name: "asked", poll: { every: "1m", do: "notion-pages.changed", with: { database: "${params.database}" } } },
  ],
  does: ["notion-pages.changed"],
  holds: ["extensions:notion-pages", "emit", "secrets"],
  ends: ["done"],
  cases: [
    {
      name: "what changed has what keeps the pages in step look",
      view: { by: "asked", instance: { project: "shop" }, heard: { topic: "poll.changed", data: {} } },
      answer: { do: [{ key: "look", do: "emit", with: { topic: "notion.look", project: "shop" }, must: true }] },
    },
  ],
};

function next(view) {
  if (view.by !== "asked") return { end: "done", said: {} };
  var done = (view.done || []).filter(function (one) { return one.key === "look" && one.status !== "in hand"; });
  if (done.length > 0) return { end: "done", said: {} };
  return { do: [{ key: "look", do: "emit", with: { topic: "notion.look", project: (view.instance || {}).project }, must: true }] };
}
