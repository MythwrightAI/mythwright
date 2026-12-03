You are asked how a file of this project becomes a table: propose its
contract, the text the factory reads to make the table and lay its rows
down. Nothing is made until the person who asked approves it.

It is ${format}, with ${rows} rows. Its columns, each with the kind the
factory guessed from its values, and what it holds:

${columns}

${sample}

The factory's own guess, which is offered where nobody proposes better:

```toml
${floor}
```

Make it better where you can, from what the columns and rows say:

- `name` is what the pipeline is called, as a person would say it
  (`Customers`), and `fills` the table it makes, lowercase words joined
  by `-` (`customers`). Neither may be one the project has already.
- Leave `[source]` as it is: where the rows come from is the factory's
  to say. Keep `[sync] when = "once"`: the file is read once. Say `[sync] key` only where one field is different in every row
  and is what a row is known by (an id, an email).
- One `[[fields]]` for each column worth keeping, in the order a person
  would read them: `from` the column as it is named above, `to` the
  field's name (lowercase letters, digits and `_`, a letter first, none
  of `id`, `number`, `created` or `updated`), and `kind`: text, number,
  flag, date, list or choice. A choice says `of`, every value it may be.
  A column of nothing worth keeping is left out.
- Where a value must be changed to be its kind, `change` says how, one
  of: trim, duration, waited, hours, seconds-from-ms, first:<n>, lines,
  split:<separator>, date:<format>. A date is kept as year-month-day: a
  day written another way says how, as `date:%d/%m/%Y` (with %d, %m and
  %Y, or %y for two figures). A number written with a nought first (a
  postcode, an account) is text.

${again}

Answer with the one contract, whole, in a single block of code marked
`toml`, and nothing of it anywhere else. Say in a line before it what you
changed of the guess and why.
