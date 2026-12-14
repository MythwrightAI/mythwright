// Session 7: agents doing real tasks on each layout. Each task is a card of the project's board, moved to ready for
// whichever agents the factory has to take; nothing here names or starts an agent's program. A card's round ends in
// review (worked) or left for a person (not worked); what its worker changed is read from its branch, or from the
// folder where it has none, and judged twice: by the program's own `design.check` and by an assertion of the task.

import { units, walk, problems } from "./model.mjs";
import { LAYOUTS, library } from "./layouts.mjs";
import { mw } from "./factory.mjs";
import { git, now } from "./disk.mjs";

export function tasksFor(master) {
  const comp = master.components.find((c) => c.name === "card-3") || master.components[2];
  const nested = master.components.find((c) => c.name === "badge-2") || master.components[1];
  const button = master.components[0];
  const count = (m, compName) => {
    const c = m.components.find((x) => x.name === compName);
    let n = 0;
    if (c) for (const u of units(m)) for (const [node] of walk(u.root)) if (node.kind === "instance" && node.props.component === c.id) n++;
    return n;
  };
  const tokenNamed = (m, id) => m.tokens.find((t) => t.id === id)?.name;
  const uses = count(master, nested.name);
  return [
    {
      name: "change a token",
      ask: "Change the light value of the token `color.accent` to `#0f766e`. Leave its dark value and every other token as they are.",
      holds: (m) => m.tokens.find((t) => t.name === "color.accent")?.light === "#0f766e",
    },
    {
      name: "add a screen",
      ask: `Add a screen named \`orders\` on a page of screens: its top frame holds a header frame with a text \`Orders\` and an instance of the component \`${button.name}\`. Use only tokens that are there.`,
      holds: (m) => {
        const s = m.screens.find((x) => x.name === "orders");
        if (!s) return false;
        const nodes = [...walk(s.root)].map(([n]) => n);
        const b = m.components.find((c) => c.name === button.name);
        return nodes.some((n) => n.kind === "text" && n.props.text === "Orders") && nodes.some((n) => n.kind === "instance" && n.props.component === b?.id);
      },
    },
    {
      name: "restyle a component",
      ask: `Restyle the component \`${comp.name}\`: its top frame's background is the token \`color.surface-raised\` and its padding the token \`space.4\`. Change nothing else.`,
      holds: (m) => {
        const c = m.components.find((x) => x.name === comp.name);
        return !!c && tokenNamed(m, c.root.style.background?.t) === "color.surface-raised" && tokenNamed(m, c.root.style.padding?.t) === "space.4";
      },
    },
    {
      name: "rename a component",
      ask: `Rename the component \`${nested.name}\` to \`pill\`, everywhere it is used. Every instance of it stays an instance of it.`,
      holds: (m) => !m.components.some((c) => c.name === nested.name) && count(m, "pill") === uses && uses > 0,
    },
  ];
}

function where(e) {
  return e === "B" ? "the design library in `design/`" : `the layout in \`layouts/${e}/\``;
}

/// The layout as the card's branch has it, or as the folder has it where the card made no branch.
function layoutOf(dir, e, card, readLayout) {
  const branches = git(dir, "branch", "--list", "--format=%(refname:short)").out.split("\n").filter((b) => b === card || b.endsWith(`/${card}`));
  if (!branches.length) return { files: readLayout(dir, e), branch: null };
  const branch = branches[0];
  const within = e === "B" ? "design" : `layouts/${e}`;
  const files = new Map();
  for (const path of git(dir, "ls-tree", "-r", "--name-only", branch, "--", within).out.split("\n").filter(Boolean)) {
    files.set(e === "B" ? path : path.slice(within.length + 1), git(dir, "show", `${branch}:${path}`).out);
  }
  return { files, branch };
}

/// The program's own check of a document, said as its library: screens, components and the canvas, against the
/// project's tokens (the check takes no tokens file of its own).
function designCheck(project, model, key) {
  const files = [...library(model)].filter(([path]) => !path.endsWith("tokens.json")).map(([path, text]) => ({ path, text }));
  const body = JSON.stringify({ blueprint: "design-storage-check", project, key, wait: true, params: { project, files } });
  const answer = mw(["api", "POST", "/api/apply", "--body", "-"], { input: body, json: true, ok: false });
  return answer.finished?.outputs?.ok === true ? 1 : 0;
}

export async function cards(ctx, master, { readLayout, SIZE, sleep }) {
  const { project, dir, say, run, entrants, given } = { ...ctx, given: ctx.given || {} };
  const wait = Number(given.card_minutes || 30) * 60000;
  for (const e of entrants) {
    for (const task of tasksFor(master)) {
      const label = task.name;
      const body = [
        `${task.ask}`,
        "",
        `Make the change in ${where(e)} only, as that layout keeps a document: \`LAYOUTS.md\` at the top of the project says how each is kept. Leave every other layout as it is.`,
        "",
        "This card is part of the design-storage experiment; the same task is given for each layout, and what is changed is checked by the program's design checks and by a test of the task.",
      ].join("\n");
      const added = mw(["board", "add", project, `${task.name} (${e})`, "--body", body, "--label", "experiment"], { json: true });
      const card = added.id;
      const began = now();
      mw(["board", "move", card, "ready"]);
      let cost;
      for (;;) {
        sleep(2000);
        cost = mw(["board", "cost", card], { json: true, ok: false });
        const item = mw(["api", "GET", `/api/board/items/${card}`], { json: true, ok: false });
        const decided = (cost.rounds || []).some((r) => r.decided?.came);
        if (decided || ["review", "done"].includes(item.status)) break;
        if (now() - began > wait) break;
      }
      const took = now() - began;
      const rounds = cost.rounds || [];
      const turns = rounds.reduce((n, r) => n + (r.spent?.turns || 0), 0);
      const came = rounds.length ? rounds[rounds.length - 1].decided?.came || "still working" : "never taken";
      const { files, branch } = layoutOf(dir, e, card, readLayout);
      const read = LAYOUTS[e].parse(files);
      const own = read.problems.length + problems(read.model).length === 0 ? 1 : 0;
      const holds = own && task.holds(read.model) ? 1 : 0;
      const checked = own ? designCheck(project, read.model, `check-${run}-${card}`) : 0;
      say(e, SIZE, 7, `${label}: done (checks and the task holds)`, holds && checked ? 1 : 0, "yes=1");
      say(e, SIZE, 7, `${label}: the program's design check`, checked, "yes=1");
      say(e, SIZE, 7, `${label}: the task's own test`, holds, "yes=1");
      say(e, SIZE, 7, `${label}: turns`, turns, "turns");
      say(e, SIZE, 7, `${label}: time`, took, "ms");
      say(e, SIZE, 7, `${label}: rounds`, rounds.length, "rounds", { note: `${card}: ${came}${branch ? `, on ${branch}` : ", no branch"}` });
    }
  }
}
