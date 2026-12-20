// Research: some questions are put to an agent of a project, and what it
// answers is kept.
//
// This is work that is not code. Each question is answered as one piece
// of work of its own (`research-answer`, beside this), one after the
// other, and how the agent is asked is one of that one's settings
// (`words`: `brief` or `careful`). So whether other words would get
// better answers is something to try.
//
// Load both, and ask:
//
//   mw blueprint load examples/research/answer.js
//   mw blueprint load examples/research/research.js
//   mw apply research --project shop --param project=shop \
//     --param 'questions=["What should a small shop measure first?"]'
//
// (`mw example add research` loads the two where there is no checkout.)
// To have each question go one of two ways, start the comparison first:
//
//   mw compare start prompts --project shop --of research-answer --per question \
//     --count question=research.answered:question:came \
//     --way brief --way careful --with careful.words=careful
//   mw compare show prompts

var meta = {
  name: "research",
  description: "Puts some questions to an agent of a project, one after another, each answer kept as a document.",
  takes: [
    { name: "project", label: "Project", kind: "text", sentence: "The project whose agent is asked." },
    { name: "questions", label: "Questions", kind: "list", sentence: "What is asked, a question each." },
    { name: "role", label: "Role", kind: "text", default: "", sentence: "Only an agent of this role is asked; any agent of the project, if empty." },
    { name: "channel", label: "Channel", kind: "text", default: "", sentence: "Where each answer is said, and where it was kept; nowhere if empty." },
  ],
  does: [],
  holds: ["agents", "channels", "records", "blueprints"],
  ends: ["done"],
  cases: [
    {
      name: "each question is asked once the one before it is answered",
      view: {
        about: { project: "shop", questions: ["Why?", "How?"], role: "", channel: "desk" },
        done: [{ key: "question-1", do: "call", status: "ended", output: { came: "answered", document: "shop-docs:why" } }],
      },
      answer: { do: [
        { key: "question-1", do: "call", with: { blueprint: "research-answer", with: { project: "shop", question: "Why?", role: "", channel: "desk" } } },
        { key: "question-2", do: "call", with: { blueprint: "research-answer", with: { project: "shop", question: "How?", role: "", channel: "desk" } } },
      ] },
    },
  ],
};

function next(view) {
  var about = view.about;
  var done = {};
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  var decided = [];
  var came = [];
  for (var at = 0; at < about.questions.length; at++) {
    var key = "question-" + (at + 1);
    decided.push({ key: key, do: "call", with: { blueprint: "research-answer", with: {
      project: about.project, question: about.questions[at], role: about.role, channel: about.channel,
    } } });
    var asked = done[key];
    if (!asked || asked.status === "in hand") return { do: decided };
    came.push(asked.status === "ended" ? asked.output.came : "unanswered");
  }
  return { end: "done", said: { came: came } };
}
