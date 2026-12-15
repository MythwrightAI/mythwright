Write the model of the simulation "${title}" in `${file}`, as its brief in
`${brief}` says. It is plain JavaScript, with no TypeScript and no
`export`, and keeps to the simulation contract:

    var meta = {
      params: [{ name: "…", kind: "number", default: 1 }],
      measures: [{ name: "…", unit: "…", min: 0 }],
    };
    function init(params, seed) { /* the starting state, plain values */ }
    function step(state) { /* the next state, plain values; nothing else is changed */ }
    function measures(state) { /* { step: …, and each measure by its name: a number } */ }
    function holds(state) { /* a sentence for each thing that does not hold; none where all do */ }

It reads no clock, calls no `Math.random` and draws nothing: whatever is
random is drawn from its seed, and the seed's next value is kept in the
state. It keeps nothing of its own between calls: all it has is the state
it is handed. As you end it is run headless from several seeds, each twice,
and must replay exactly, its measures within what its `meta` says.
