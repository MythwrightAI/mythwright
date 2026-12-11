// The cases of std/council-session (`council-session.js`): each a view and what it answers. Put before that text as it ships
// (`behaviours::SCRIPTS` joins the two into the one text a blueprint is), so that a factory's own copy of it reads
// as one script. A function, so that they are made as its meta is, once the names they use there are given.

function cases() {
  return [
    {
      name: "says in the thread who is asked",
      view: { about: { channel: "c1", root: "m1", council: "review", seats: [{ kind: "agent", who: "ann" }, { kind: "agent", who: "bo" }], mode: "independent", outcome: "verdict" }, done: [] },
      answer: { do: [{ key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council", body: "Asking 2 seats: ann and bo, each for itself, for a verdict." } }] },
    },
    {
      name: "counts the seats once each has answered",
      view: {
        about: { channel: "c1", channel_name: "shop", root: "m1", asked: "@review look", asker: "user:u1", asker_name: "Ada", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, within: "" },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Look." } },
          { key: "seat-1", do: "agent.task", status: "ended", output: { slot: "ann", decision: "approve", reply: "Fine.", cost_usd: 0.5, duration_ms: 2000 } },
        ],
      },
      answer: { do: [
        { key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council", body: "Asking 1 seat: ann, each for itself, for a verdict." } },
        { key: "asks", do: "text.put", with: { parts: [{ from: "council.md", with: { council: "review", channel: "shop", seats: 1, asker: "Ada", asked: "@review look",
          mode: [{ from: "council/independent.md" }], how: [{ from: "council/verdict.md", with: { yes: "approve", no: "reject", scale: 10 } }] } }] } },
        { key: "seat-1", do: "agent.task", with: { slot: "ann", channel: "c1", thread: "thread:m1", prompt: "Look.", options: ["approve", "reject"], asking: "m1:seat-1", within: "" } },
        { key: "tally", do: "council.tally", with: { outcome: "verdict", seats: [{ by: "ann", decision: "approve", words: "Fine.", cost_usd: 0.5, took_ms: 2000 }], needed: 0, yes: "approve", no: "reject", scale: 10 } },
      ] },
    },
    {
      name: "keeps the session as a row of its council's sessions as it begins, the second round of the branch it is about",
      view: {
        about: { channel: "c1", root: "m1", asked: "@review look again: the branch shop-12", asker: "user:u1", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", project: "shop", sessions: "shop-review-sessions", seats_table: "shop-review-seats" },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "about", do: "council.about", status: "ended", output: { about: "branch shop-12", kind: "branch", named: "shop-12" } },
          { key: "row", do: "record.add", status: "ended", output: { id: "s-3" } },
          { key: "rounds", do: "rows.read", status: "ended", output: { chosen: [{ id: "s-1", outcome: "failed" }, { id: "s-3", outcome: "asking" }] } },
        ],
      },
      answer: { do: [
        { key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council", body: "Asking 1 seat: ann, each for itself, for a verdict." } },
        { key: "about", do: "council.about", with: { asked: "@review look again: the branch shop-12", project: "shop" } },
        { key: "row", do: "record.add", with: { project: "shop", collection: "shop-review-sessions", fields: {
          title: "@review look again: the branch shop-12", asked_by: "user:u1", about: "branch shop-12", outcome: "asking",
          counted_as: "verdict", talked_over: false, seats: 1, channel: "c1", thread: "m1" } } },
        { key: "rounds", do: "rows.read", with: { project: "shop", collection: "shop-review-sessions", saying: { about: "branch shop-12" } } },
        { key: "round", do: "record.update", with: { id: "s-3", fields: { round: 2 } } },
      ] },
    },
    {
      name: "in its project's tables of councils, its row says its council and its rounds are its council's alone",
      view: {
        about: { channel: "c1", root: "m1", asked: "@review look again: the branch shop-12", asker: "user:u1", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", project: "shop", sessions: "review-councils", seats_table: "review-council-seats" },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "about", do: "council.about", status: "ended", output: { about: "branch shop-12", kind: "branch", named: "shop-12" } },
          { key: "row", do: "record.add", status: "ended", output: { id: "s-3" } },
          { key: "rounds", do: "rows.read", status: "ended", output: { chosen: [{ id: "s-3", outcome: "asking" }] } },
        ],
      },
      answer: { do: [
        { key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council", body: "Asking 1 seat: ann, each for itself, for a verdict." } },
        { key: "about", do: "council.about", with: { asked: "@review look again: the branch shop-12", project: "shop" } },
        { key: "row", do: "record.add", with: { project: "shop", collection: "review-councils", fields: {
          title: "@review look again: the branch shop-12", asked_by: "user:u1", about: "branch shop-12", outcome: "asking",
          counted_as: "verdict", talked_over: false, seats: 1, channel: "c1", thread: "m1", council: "review" } } },
        { key: "rounds", do: "rows.read", with: { project: "shop", collection: "review-councils", saying: { about: "branch shop-12", council: "review" } } },
        { key: "round", do: "record.update", with: { id: "s-3", fields: { round: 1 } } },
      ] },
    },
    {
      name: "with a room, says in the asking thread who is asked and where they answer",
      view: { about: { channel: "c1", root: "m1", council: "review", seats: [{ kind: "agent", who: "ann" }, { kind: "agent", who: "bo" }], mode: "independent", outcome: "verdict",
        room: "c2", room_name: "shop-review-room" }, done: [] },
      answer: { do: [{ key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council",
        body: "Asking 2 seats: ann and bo, each for itself, for a verdict. Each answers in #shop-review-room." } }] },
    },
    {
      name: "with a room, hands each agent seat a ballot there and asks it in that ballot's thread",
      view: {
        about: { channel: "c1", channel_name: "shop", root: "m1", asked: "@review look", asker: "user:u1", asker_name: "Ada", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, within: "",
          room: "c2", room_name: "shop-review-room" },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Look." } },
          { key: "ballot-1", do: "channel.post", status: "ended", output: { id: "b1" } },
        ],
      },
      answer: { do: [
        { key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council", body: "Asking 1 seat: ann, each for itself, for a verdict. Each answers in #shop-review-room." } },
        { key: "asks", do: "text.put", with: { parts: [{ from: "council.md", with: { council: "review", channel: "shop", seats: 1, asker: "Ada", asked: "@review look",
          mode: [{ from: "council/ballot.md", with: { room: "shop-review-room" } }], how: [{ from: "council/verdict.md", with: { yes: "approve", no: "reject", scale: 10 } }] } }] } },
        { key: "ballot-1", do: "channel.post", with: { channel: "c2",
          body: "Ballot 1 of 1, for ann: what review in #shop was asked by Ada, a verdict (approve or reject).\n\n> @\u200breview look" } },
        { key: "seat-1", do: "agent.task", with: { slot: "ann", channel: "c2", thread: "thread:b1", prompt: "Look.", options: ["approve", "reject"], asking: "m1:seat-1", within: "" } },
      ] },
    },
    {
      name: "with ballots, writes a seat's ballot as a row of its council's ballots before it is asked",
      view: {
        about: { channel: "c1", channel_name: "shop", root: "m1", asked: "@review look", asker: "user:u1", asker_name: "Ada", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, within: "30m",
          project: "shop", sessions: "council-sessions", seats_table: "council-ballots", ballots: true },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "about", do: "council.about", status: "ended", output: { about: "" } },
          { key: "row", do: "record.add", status: "ended", output: { id: "s-3" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Look." } },
        ],
      },
      answer: { do: [
        { key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council", body: "Asking 1 seat: ann, each for itself, for a verdict." } },
        { key: "about", do: "council.about", with: { asked: "@review look", project: "shop" } },
        { key: "row", do: "record.add", with: { project: "shop", collection: "council-sessions", fields: {
          title: "@review look", asked_by: "user:u1", about: "", outcome: "asking", counted_as: "verdict", talked_over: false, seats: 1,
          channel: "c1", thread: "m1", council: "review" } } },
        { key: "asks", do: "text.put", with: { parts: [{ from: "council.md", with: { council: "review", channel: "shop", seats: 1, asker: "Ada", asked: "@review look",
          mode: [{ from: "council/independent.md" }], how: [{ from: "council/verdict.md", with: { yes: "approve", no: "reject", scale: 10 } }] } }] } },
        { key: "ballot-row-1", do: "record.add", with: { project: "shop", collection: "council-ballots", fields: {
          title: "ann", council: "review", session: "s-3", seat: 1, question: 1, kind: "agent", round: 1, about: "",
          format: "verdict: approve or reject", handed: "@review look", within: "30m", word_before: "", status: "handed" } } },
      ] },
    },
    {
      name: "with ballots, an agent's answer that does not end with a word it counts is asked once more in the same thread",
      view: {
        about: { channel: "c1", channel_name: "shop", root: "m1", asked: "@review look", asker: "user:u1", asker_name: "Ada", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, within: "",
          ballots: true },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Look." } },
          { key: "seat-1", do: "agent.task", status: "ended", output: { slot: "ann", decision: null, reply: "It looks fine to me." } },
          { key: "seat-1-again-asks", do: "text.put", status: "ended", output: { text: "Again." } },
        ],
      },
      answer: { do: [
        { key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council", body: "Asking 1 seat: ann, each for itself, for a verdict." } },
        { key: "asks", do: "text.put", with: { parts: [{ from: "council.md", with: { council: "review", channel: "shop", seats: 1, asker: "Ada", asked: "@review look",
          mode: [{ from: "council/independent.md" }], how: [{ from: "council/verdict.md", with: { yes: "approve", no: "reject", scale: 10 } }] } }] } },
        { key: "seat-1", do: "agent.task", with: { slot: "ann", channel: "c1", thread: "thread:m1", prompt: "Look.", options: ["approve", "reject"], asking: "m1:seat-1", within: "" } },
        { key: "seat-1-again-asks", do: "text.put", with: { parts: [{ from: "council/again.md", with: { fits: "`approve` or `reject`" } }] } },
        { key: "seat-1-again", do: "agent.task", with: { slot: "ann", channel: "c1", thread: "thread:m1", prompt: "Again.", options: ["approve", "reject"], asking: "m1:seat-1:again", within: "" } },
      ] },
    },
    {
      name: "with ballots, a second miss is no answer",
      view: {
        about: { channel: "c1", channel_name: "shop", root: "m1", asked: "@review look", asker: "user:u1", asker_name: "Ada", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, within: "",
          ballots: true },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Look." } },
          { key: "seat-1", do: "agent.task", status: "ended", output: { slot: "ann", decision: null, reply: "It looks fine to me." } },
          { key: "seat-1-again-asks", do: "text.put", status: "ended", output: { text: "Again." } },
          { key: "seat-1-again", do: "agent.task", status: "ended", output: { slot: "ann", decision: null, reply: "Still fine." } },
        ],
      },
      answer: { do: [
        { key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council", body: "Asking 1 seat: ann, each for itself, for a verdict." } },
        { key: "asks", do: "text.put", with: { parts: [{ from: "council.md", with: { council: "review", channel: "shop", seats: 1, asker: "Ada", asked: "@review look",
          mode: [{ from: "council/independent.md" }], how: [{ from: "council/verdict.md", with: { yes: "approve", no: "reject", scale: 10 } }] } }] } },
        { key: "seat-1", do: "agent.task", with: { slot: "ann", channel: "c1", thread: "thread:m1", prompt: "Look.", options: ["approve", "reject"], asking: "m1:seat-1", within: "" } },
        { key: "seat-1-again-asks", do: "text.put", with: { parts: [{ from: "council/again.md", with: { fits: "`approve` or `reject`" } }] } },
        { key: "seat-1-again", do: "agent.task", with: { slot: "ann", channel: "c1", thread: "thread:m1", prompt: "Again.", options: ["approve", "reject"], asking: "m1:seat-1:again", within: "" } },
        { key: "tally", do: "council.tally", with: { outcome: "verdict", seats: [{ by: "ann", decision: "", words: "could not answer: twice it did not end with `approve` or `reject`", answered: false, again: true }],
          needed: 0, yes: "approve", no: "reject", scale: 10 } },
      ] },
    },
    {
      name: "with ballots, it ends saying what they came to and nothing of their words",
      view: {
        about: { channel: "c1", channel_name: "shop", root: "m1", asked: "@review look", asker: "user:u1", asker_name: "Ada", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, within: "",
          ballots: true },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Look." } },
          { key: "seat-1", do: "agent.task", status: "ended", output: { slot: "ann", decision: "approve", reply: "Fine.", cost_usd: 0.5, duration_ms: 2000 } },
          { key: "tally", do: "council.tally", status: "ended", output: { came: "passed", says: "Approved: 1 of 1.", figures: { approved: 1 }, decisions: ["approve"] } },
          { key: "said", do: "channel.post", status: "ended", output: { id: "m3" } },
          { key: "told", do: "inbox.tell", status: "ended", output: {} },
        ],
      },
      answer: { end: "done", said: { came: "passed", says: "Approved: 1 of 1.", figures: { approved: 1 } } },
    },
    {
      name: "blind, says in the asking thread that each answers in a channel of its own",
      view: { about: { channel: "c1", root: "m1", council: "review", seats: [{ kind: "agent", who: "ann" }, { kind: "agent", who: "bo" }], mode: "independent", outcome: "verdict",
        room: "c2", room_name: "shop-review-room", blind: true }, done: [] },
      answer: { do: [{ key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council",
        body: "Asking 2 seats: ann and bo, each for itself, for a verdict. Each answers in a channel of its own." } }] },
    },
    {
      name: "blind, makes a seat's channel kept to it, brings its agent in to answer, hands its ballot there and asks it in that ballot's thread",
      view: {
        about: { channel: "c1", channel_name: "shop", root: "m1", asked: "@review look", asker: "user:u1", asker_name: "Ada", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, within: "",
          project: "shop", room: "c2", room_name: "shop-review-room", blind: true },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Look." } },
          { key: "seat-channel-1", do: "channel.ensure", status: "ended", output: { id: "k1" } },
          { key: "seat-in-1", do: "channel.bring", status: "ended", output: { brought: true } },
          { key: "ballot-1", do: "channel.post", status: "ended", output: { id: "b1" } },
        ],
      },
      answer: { do: [
        { key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council",
          body: "Asking 1 seat: ann, each for itself, for a verdict. Each answers in a channel of its own." } },
        { key: "asks", do: "text.put", with: { parts: [{ from: "council.md", with: { council: "review", channel: "shop", seats: 1, asker: "Ada", asked: "@review look",
          mode: [{ from: "council/blind.md" }], how: [{ from: "council/verdict.md", with: { yes: "approve", no: "reject", scale: 10 } }] } }] } },
        { key: "seat-channel-1", do: "channel.ensure", with: { name: "@review in #shop · ann", project: "shop", kept: true,
          topic: "Where ann answers the ballots of @review in #shop, kept to it and whoever applied the council." } },
        { key: "seat-in-1", do: "channel.bring", with: { channel: "k1", agent: "ann" } },
        { key: "ballot-1", do: "channel.post", with: { channel: "k1",
          body: "Ballot 1 of 1, for ann: what review in #shop was asked by Ada, a verdict (approve or reject).\n\n> @\u200breview look" } },
        { key: "seat-1", do: "agent.task", with: { slot: "ann", channel: "k1", thread: "thread:b1", prompt: "Look.", options: ["approve", "reject"], asking: "m1:seat-1", within: "" } },
      ] },
    },
    {
      name: "blind, a seat whose agent could not be brought into its channel has not answered, saying why",
      view: {
        about: { channel: "c1", channel_name: "shop", root: "m1", asked: "@review look", asker: "user:u1", asker_name: "Ada", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, within: "",
          project: "shop", blind: true },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Look." } },
          { key: "seat-channel-1", do: "channel.ensure", status: "ended", output: { id: "k1" } },
          { key: "seat-in-1", do: "channel.bring", status: "failed", why: "`ann` works with no wall" },
        ],
      },
      answer: { do: [
        { key: "opened", do: "channel.post", with: { channel: "c1", thread: "m1", as: "review", kind: "council",
          body: "Asking 1 seat: ann, each for itself, for a verdict. Each answers in a channel of its own." } },
        { key: "asks", do: "text.put", with: { parts: [{ from: "council.md", with: { council: "review", channel: "shop", seats: 1, asker: "Ada", asked: "@review look",
          mode: [{ from: "council/blind.md" }], how: [{ from: "council/verdict.md", with: { yes: "approve", no: "reject", scale: 10 } }] } }] } },
        { key: "seat-channel-1", do: "channel.ensure", with: { name: "@review in #shop · ann", project: "shop", kept: true,
          topic: "Where ann answers the ballots of @review in #shop, kept to it and whoever applied the council." } },
        { key: "seat-in-1", do: "channel.bring", with: { channel: "k1", agent: "ann" } },
        { key: "tally", do: "council.tally", with: { outcome: "verdict", seats: [{ by: "ann", decision: "", words: "could not answer: it could not be brought into its channel: `ann` works with no wall", answered: false }],
          needed: 0, yes: "approve", no: "reject", scale: 10 } },
      ] },
    },
    {
      name: "with memory own, an agent is handed its own word and reason of the round before about the same thing",
      view: {
        about: { channel: "c1", channel_name: "shop", root: "m1", asked: "@review look again: the branch shop-12", asker: "user:u1", asker_name: "Ada", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, within: "",
          project: "shop", sessions: "council-sessions", seats_table: "council-ballots", ballots: true, memory: "own" },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "about", do: "council.about", status: "ended", output: { about: "branch shop-12" } },
          { key: "row", do: "record.add", status: "ended", output: { id: "s-3" } },
          { key: "rounds", do: "rows.read", status: "ended", output: { chosen: [{ id: "s-1", outcome: "failed" }, { id: "s-3", outcome: "asking" }] } },
          { key: "round", do: "record.update", status: "ended", output: {} },
          { key: "before", do: "rows.read", status: "ended", output: { chosen: [{ title: "ann", word: "reject", reason: "The total is wrong.", question: 1, status: "answered" }] } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Look." } },
          { key: "ballot-row-1", do: "record.add", status: "ended", output: { id: "b-1" } },
          { key: "seat-1-remembers", do: "text.put", status: "ended", output: { text: "Before: reject." } },
        ],
      },
      answer: { do: [
        { do: "channel.post", key: "opened", with: { as: "review", body: "Asking 1 seat: ann, each for itself, for a verdict.", channel: "c1", kind: "council", thread: "m1" } },
        { do: "council.about", key: "about", with: { asked: "@review look again: the branch shop-12", project: "shop" } },
        { do: "record.add", key: "row", with: { collection: "council-sessions", fields: { about: "branch shop-12", asked_by: "user:u1", channel: "c1", council: "review", counted_as: "verdict", outcome: "asking", seats: 1, talked_over: false, thread: "m1", title: "@review look again: the branch shop-12" }, project: "shop" } },
        { do: "rows.read", key: "rounds", with: { collection: "council-sessions", project: "shop", saying: { about: "branch shop-12", council: "review" } } },
        { do: "record.update", key: "round", with: { fields: { round: 2 }, id: "s-3" } },
        { do: "rows.read", key: "before", with: { collection: "council-ballots", project: "shop", saying: { session: "s-1" } } },
        { do: "text.put", key: "asks", with: { parts: [{ from: "council.md", with: { asked: "@review look again: the branch shop-12", asker: "Ada", channel: "shop", council: "review", how: [{ from: "council/verdict.md", with: { no: "reject", scale: 10, yes: "approve" } }], mode: [{ from: "council/independent.md" }], seats: 1 } }] } },
        { do: "record.add", key: "ballot-row-1", with: { collection: "council-ballots", fields: { about: "branch shop-12", council: "review", format: "verdict: approve or reject", handed: "@review look again: the branch shop-12", kind: "agent", question: 1, round: 2, seat: 1, session: "s-3", status: "handed", title: "ann", within: "", word_before: "reject" }, project: "shop" } },
        { do: "text.put", key: "seat-1-remembers", with: { parts: [{ from: "council/before-own.md", with: { came: "failed", reason: "The total is wrong.", word: "reject" } }] } },
        { do: "agent.task", key: "seat-1", with: { asking: "m1:seat-1", channel: "c1", options: ["approve", "reject"], prompt: "Look.\n\nBefore: reject.", slot: "ann", thread: "thread:m1", within: "" } },
      ] },
    },
    {
      name: "of two questions, the second is asked where the first leads to it, its steps its own",
      view: {
        about: { channel: "c1", channel_name: "shop", root: "m1", asked: "@review look", asker: "user:u1", asker_name: "Ada", council: "review",
          seats: [{ kind: "agent", who: "ann" }], mode: "independent", outcome: "verdict", needed: 0, yes: "approve", no: "reject", scale: 10, within: "",
          questions: [{ words: "", outcome: "verdict", leads: { passed: 2 } }, { words: "Now score it.", outcome: "score", scale: 10, pass: 7 }] },
        done: [
          { key: "opened", do: "channel.post", status: "ended", output: { id: "m2" } },
          { key: "asks", do: "text.put", status: "ended", output: { text: "Look." } },
          { key: "seat-1", do: "agent.task", status: "ended", output: { slot: "ann", decision: "approve", reply: "Fine." } },
          { key: "tally", do: "council.tally", status: "ended", output: { came: "passed", says: "Approved: 1 of 1.", decisions: ["approve"] } },
          { key: "q2-asks", do: "text.put", status: "ended", output: { text: "Score." } },
        ],
      },
      answer: { do: [
        { do: "channel.post", key: "opened", with: { as: "review", body: "Asking 1 seat: ann, each for itself, for a verdict.", channel: "c1", kind: "council", thread: "m1" } },
        { do: "text.put", key: "asks", with: { parts: [{ from: "council.md", with: { asked: "@review look", asker: "Ada", channel: "shop", council: "review", how: [{ from: "council/verdict.md", with: { no: "reject", scale: 10, yes: "approve" } }], mode: [{ from: "council/independent.md" }], seats: 1 } }] } },
        { do: "agent.task", key: "seat-1", with: { asking: "m1:seat-1", channel: "c1", options: ["approve", "reject"], prompt: "Look.", slot: "ann", thread: "thread:m1", within: "" } },
        { do: "council.tally", key: "tally", with: { needed: 0, no: "reject", outcome: "verdict", scale: 10, seats: [{ by: "ann", cost_usd: null, decision: "approve", took_ms: null, words: "Fine." }], yes: "approve" } },
        { do: "text.put", key: "q2-asks", with: { parts: [{ from: "council.md", with: { asked: "@review look", asker: "Ada", channel: "shop", council: "review", how: [{ from: "council/question.md", with: { nth: 2, of: 2, words: "Now score it." } }, { from: "council/score.md", with: { no: "reject", scale: 10, yes: "approve" } }], mode: [{ from: "council/independent.md" }], seats: 1 } }] } },
        { do: "agent.task", key: "q2-seat-1", with: { asking: "m1:q2-seat-1", channel: "c1", options: ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"], prompt: "Score.", slot: "ann", thread: "thread:m1", within: "" } },
      ] },
    },
  ];
}
