// A check's own blueprint, written as JavaScript and loaded as a person
// loads one (`mw blueprint load`), for what a check sets up: tables, a
// card, a message, something that hears an event.
//
// `blueprint(...)` writes the text. What it does is said as steps done one
// after another, each a decision (`{ key, do, with }`, with what a decision
// may carry beside: `device`, `timeout`, `labels`, `env`, and `each`, the list
// it is done for). A step's `with`
// (and its `when`, which leaves it out where it answers no) may be a
// function, called with what the run is handed, `{ about, out, heard,
// instance }`, where `out` is what each step before it gave, by its key.
// A function is put in the text as its own source, so it may use nothing
// of the check around it: what it needs is a setting (`takes`), or written
// into it. `on` is what it hears, each by the name its handler is called,
// `{ hears: { on, where, outside, scope }, steps }`; `steps` is what is done
// as it is applied. Every step must end well, one that fails failing its
// run, unless it says `must: false`: then what it gave, or `null`, is in `out`.
//
// `loaded(cli, dir, written, ...)` saves the text where the check keeps its
// files and loads it, with what is said after it (`--project`).

/** The text of a blueprint that does `steps` in turn, and each handler's in `on`. */
export function blueprint({ name, version, description, takes = [], holds = [], steps = [], on = {}, ends = ['done'], said, ...more }) {
  const flows = { '': steps, ...Object.fromEntries(Object.entries(on).map(([handler, one]) => [handler, one.steps ?? []])) };
  const does = [...new Set(Object.values(flows).flat().map((step) => step.do))].filter((one) => !RUNNERS.has(one));
  const meta = {
    name,
    ...(version === undefined ? {} : { version: String(version) }),
    ...(description ? { description } : {}),
    takes,
    hears: Object.entries(on).map(([handler, one]) => ({ name: handler, ...one.hears })),
    does,
    holds,
    ends,
    ...more,
  };
  const flowText = Object.entries(flows)
    .map(([handler, list]) => `  ${JSON.stringify(handler)}: [\n${list.map(stepText).join(',\n')}\n  ]`)
    .join(',\n');
  return `// ${description ?? name}: a check's own blueprint.
var meta = ${JSON.stringify(meta, null, 2)};

var FLOWS = {
${flowText}
};

var SAID = ${said ? String(said) : 'null'};

function next(view) {
  var flow = FLOWS[view.by || ""] || [];
  var handed = { about: view.about || {}, out: {}, heard: view.heard || null, instance: view.instance || {} };
  var done = {};
  (view.done || []).forEach(function (one) { done[one.key] = one; });
  var decided = [];
  for (var at = 0; at < flow.length; at++) {
    var step = flow[at];
    if (step.when && !step.when(handed)) continue;
    var decision = { key: step.key, do: step.do, with: typeof step.with === "function" ? step.with(handed) : (step.with || {}), must: step.must !== false };
    ["device", "timeout", "labels", "env", "each"].forEach(function (field) {
      if (step[field] !== undefined) decision[field] = typeof step[field] === "function" ? step[field](handed) : step[field];
    });
    decided.push(decision);
    var had = done[step.key];
    if (!had || had.status === "in hand") return { do: decided };
    handed.out[step.key] = had.status === "ended" ? had.output : null;
  }
  var end = { end: ${JSON.stringify(ends[0])} };
  if (SAID && !view.by) end.said = SAID(handed);
  return end;
}
`;
}

/** What the runner does itself (`behaviour::read::OWN`), which a blueprint does not list among the actions it does. */
const RUNNERS = new Set(['emit', 'set', 'keep', 'drop', 'wait', 'start', 'call', 'stop', 'measure', 'log', 'fail', 'each']);

/** One step as the text says it: its fields as JSON, a function as its source. */
function stepText(step) {
  const fields = Object.entries(step).map(([field, value]) => `${JSON.stringify(field)}: ${typeof value === 'function' ? String(value) : JSON.stringify(value)}`);
  return `    { ${fields.join(', ')} }`;
}

/** Saves `text` as `<dir>/<name>.js` and loads it; `more` is what the load is told beside (`--project`, `p`). */
export async function loaded(cli, dir, text, ...more) {
  const { writeFile, mkdir } = await import('node:fs/promises');
  const { join } = await import('node:path');
  const name = /"name": "([^"]+)"/.exec(text)[1];
  await mkdir(dir, { recursive: true });
  const file = join(dir, `${name.replace(/\//g, '-')}.js`);
  await writeFile(file, text);
  await cli('blueprint', 'load', file, ...more);
  return name;
}
