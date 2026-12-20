// jira/issues-timer: asks Jira once a minute which issues of the Jira
// project changed, for a factory that Jira cannot reach, and has
// `jira/issues` look when any did. It is started by `jira/issues` where
// that was applied with `timer`, and stopped by it where it was not.
//
// What the blueprint of the same name did (version 1, in the manifest), as
// a blueprint: the asking is the runner's, on a timer, and what it hears
// when the answer is another is said to what keeps the issues in step.

var meta = {
  name: "jira/issues-timer",
  version: "5",
  description: "Asks Jira once a minute which issues changed, for a factory Jira cannot reach, and has the issues blueprint look when any did.",
  takes: [
    { name: "site", label: "Site", kind: "text", sentence: "The address of the Jira site." },
    { name: "jira_project", label: "Jira project", kind: "text", sentence: "The key of the Jira project." },
    { name: "key", label: "Secret name", kind: "text", sentence: "A secret the factory keeps that the program acts as in Jira." },
  ],
  env: { JIRA_KEY: { secret: "${params.key}" } },
  hears: [
    { name: "asked", poll: { every: "1m", do: "jira.changed", with: { site: "${params.site}", project: "${params.jira_project}" } } },
  ],
  does: ["jira.changed"],
  holds: ["extensions:jira", "emit", "secrets"],
  ends: ["done"],
  cases: [
    {
      name: "what changed has what keeps the issues in step look",
      view: { by: "asked", instance: { project: "shop" }, heard: { topic: "poll.changed", data: {} } },
      answer: { do: [{ key: "look", do: "emit", with: { topic: "jira.look", project: "shop" }, must: true }] },
    },
  ],
};

function next(view) {
  if (view.by !== "asked") return { end: "done", said: {} };
  var done = (view.done || []).filter(function (one) { return one.key === "look" && one.status !== "in hand"; });
  if (done.length > 0) return { end: "done", said: {} };
  return { do: [{ key: "look", do: "emit", with: { topic: "jira.look", project: (view.instance || {}).project }, must: true }] };
}
