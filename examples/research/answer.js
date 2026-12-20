// One question, put to an agent of a project.
//
// What the agent is told is in `WORDS` below, with the question in it, in
// one of two ways: briefly (`brief`), or saying first what it would need
// to check and marking what it is unsure of (`careful`). Its answer is
// kept as a document of the project's library, called after the
// question, and what came of asking is said as an event
// (`research.answered`), which is what a comparison of two ways of asking
// counts.
//
// It is asked by `research` (beside this) once for each question, so a
// comparison of `research-answer` gives each question one of its ways.

var meta = {
  name: "research-answer",
  description: "Puts one question to an agent of a project, and keeps its answer as a document of the project's library.",
  takes: [
    { name: "project", label: "Project", kind: "text", sentence: "The project whose agent is asked, and whose library keeps the answer." },
    { name: "question", label: "Question", kind: "text", sentence: "What is asked." },
    { name: "role", label: "Role", kind: "text", default: "", sentence: "Only an agent of this role is asked; any agent of the project, if empty." },
    { name: "channel", label: "Channel", kind: "text", default: "", sentence: "Where the answer is said, and where it was kept; nowhere if empty." },
    { name: "words", label: "How to ask", choices: ["brief", "careful"], kind: "text", default: "brief", sentence: "How the agent is asked: `brief` or `careful`." },
  ],
  does: ["agent.task", "record.add", "channel.post"],
  holds: ["agents", "channels", "records"],
  ends: ["done"],
  cases: [
    {
      name: "the agent is asked in the words chosen, with the question in them",
      view: { about: { project: "shop", question: "Which shelf sells most?", role: "", channel: "", words: "careful" }, done: [] },
      answer: { do: [{ key: "answer", do: "agent.task", with: {
        prompt: "Somebody who works on this project asks:\n\nWhich shelf sells most?\n\nFirst say what you would need to check to be sure of the answer. Then answer, and mark each thing you are not sure of with \"(unsure)\". End with the one thing you would look up next. Look nothing up and run nothing yet.\n\nChoose `answered` only if nothing in your answer is marked, and `unsure` otherwise.",
        role: "", if_available: true, channel: "", options: ["answered", "unsure"],
      } }] },
    },
    {
      name: "with nobody to ask, that is said and counted",
      view: {
        about: { project: "shop", question: "Who counts the till?", role: "", channel: "desk", words: "brief" },
        done: [{ key: "answer", do: "agent.task", status: "ended", output: { available: false } }],
      },
      answer: { do: [
        { key: "answer", do: "agent.task", with: {
          prompt: "Somebody who works on this project asks:\n\nWho counts the till?\n\nAnswer in five lines or fewer, from what you already know. Look nothing up and run nothing.\n\nChoose `answered` if you are confident of what you said, and `unsure` if you are not.",
          role: "", if_available: true, channel: "desk", options: ["answered", "unsure"],
        } },
        { key: "nobody", do: "channel.post", with: { channel: "desk", body: "Nothing was answered to \"Who counts the till?\": there is no agent to ask" } },
        { key: "unanswered", do: "emit", with: { topic: "research.answered", project: "shop", question: "Who counts the till?", came: "unanswered" } },
      ] },
    },
  ],
};

// What the agent is told, each way. The first line and the question are
// the same in both, so that what differs is only how it is asked.
var WORDS = {
  brief: "Answer in five lines or fewer, from what you already know. Look nothing up and run nothing.\n\n" +
    "Choose `answered` if you are confident of what you said, and `unsure` if you are not.",
  careful: "First say what you would need to check to be sure of the answer. Then answer, and mark each thing " +
    "you are not sure of with \"(unsure)\". End with the one thing you would look up next. Look nothing up and " +
    "run nothing yet.\n\nChoose `answered` only if nothing in your answer is marked, and `unsure` otherwise.",
};

function found(view, key) {
  return (view.done || []).filter(function (one) { return one.key === key; })[0];
}

function waiting(one) {
  return !one || one.status === "in hand";
}

function next(view) {
  var about = view.about;
  var words = WORDS[about.words];
  if (!words) throw new Error("`words` is `brief` or `careful`, and it says `" + about.words + "`");
  var decided = [{ key: "answer", do: "agent.task", with: {
    prompt: "Somebody who works on this project asks:\n\n" + about.question + "\n\n" + words,
    role: about.role,
    if_available: true,
    // It says its answer where the work is reported, as itself.
    channel: about.channel,
    options: ["answered", "unsure"],
  } }];
  var answer = found(view, "answer");
  if (waiting(answer)) return { do: decided };
  var answered = answer.status === "ended" && answer.output.available;
  var nothing = function (why) {
    if (about.channel !== "") {
      decided.push({ key: "nobody", do: "channel.post", with: {
        channel: about.channel, body: "Nothing was answered to \"" + about.question + "\": " + why,
      } });
    }
    decided.push({ key: "unanswered", do: "emit", with: {
      topic: "research.answered", project: about.project, question: about.question, came: "unanswered",
    } });
    var left = decided.filter(function (one) { return waiting(found(view, one.key)); });
    if (left.length > 0) return { do: decided };
    return { end: "done", said: { came: "unanswered", document: "" } };
  };
  if (!answered) return nothing(answer.status === "failed" ? answer.why : "there is no agent to ask");

  // The answer is a document of the project's library, called after the question.
  decided.push({ key: "kept", do: "record.add", with: {
    project: about.project, collection: "docs",
    fields: { title: about.question, body: answer.output.reply, tags: ["research"] },
  } });
  var kept = found(view, "kept");
  if (waiting(kept)) return { do: decided };
  var document = kept.status === "ended" ? kept.output.id : "";
  if (document !== "" && about.channel !== "") {
    decided.push({ key: "where", do: "channel.post", with: {
      channel: about.channel,
      body: "The answer to \"" + about.question + "\" is in the library, as " + document + ".",
    } });
  }
  // An agent that chose neither is taken to have answered.
  var came = answer.output.decision || "answered";
  decided.push({ key: "said", do: "emit", with: {
    topic: "research.answered", project: about.project, question: about.question, came: came,
    by: answer.output.slot,
  } });
  var left = decided.filter(function (one) { return waiting(found(view, one.key)); });
  if (left.length > 0) return { do: decided };
  return { end: "done", said: { came: came, document: document } };
}
