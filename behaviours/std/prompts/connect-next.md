A file of this project is kept in sync with a table, and the file has
changed its shape since its contract was approved:

${changed}

Propose the contract's next version: the text the factory reads to keep
the table, which nothing changes until the person who began this round
approves it. The contract in force:

```toml
${was}
```

The file now is ${format}, with ${rows} rows. Its columns, each with the
kind the factory guessed from its values, and what it holds:

${columns}

${sample}

The factory's own guess at the next version, which is offered where
nobody proposes better:

```toml
${floor}
```

Make it better where you can:

- Keep `name`, `fills`, `[source]` and `[sync]` as they are: it is the
  same pipeline, filling the same table, and every row is found by the
  same key.
- A field the table has keeps its kind: a column that holds another kind
  now is written to a new field (a new `to`). A column gone from the file
  is left out; the table keeps its field and what its rows say there.
- A new column worth keeping is a new `[[fields]]`, with `from` the
  column as it is named above, `to` a name the table has not got
  (lowercase letters, digits and `_`, a letter first), `kind` (text,
  number, flag, date, list or choice; a choice says `of`) and, where a
  value must be changed to be its kind, `change` (trim, duration, waited,
  hours, seconds-from-ms, first:<n>, lines, split:<separator>,
  date:<format>).

${again}

Answer with the one contract, whole, in a single block of code marked
`toml`, and nothing of it anywhere else. Say in a line before it what you
changed and why.
