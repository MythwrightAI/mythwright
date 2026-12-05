# 0001: A form is a view of a table

## Status

accepted

## Date

2026-12-05

## Context

The owner, 2026-12-04: "for web elements we'll need a form of some sort. one use case would be to put a form in a
space and have other users enter data into it and the submission sends the data as an entry in another table". The
design is `docs/design/forms.md` (card mythwright-926), approved by @design in its second round, 7 of 10.

## Decision

A form is a view of a table, laid out as `form`: its questions are fields of that table, and sending it adds one row
to the table, as whoever sends it, through the same add path any row takes.

## Reasons

It is what the Notion model does, which the client follows where nothing argues otherwise. A row sent is a row like
any other: its history, its automations, its windows and its views are those every row has, with nothing built
twice. A form follows its table: a field renamed or taken away is the question's, at once.

## Alternatives considered

- **A form as a kind of thing of its own**, with its own store of answers. It would need its own history, search,
  permissions and copies, and answers people would then want as rows of a table anyway.

## Consequences

A view now holds a permission (who may send), so changing a table's views is one write that says it
(`Collections::change_views`, F0). A form can be made only on a table a person writes by hand and nothing steers.

## Where it lives

`crates/typed/src/forms.rs` (what a form is and its checks), `crates/typed/src/views.rs` (`View::form`),
`crates/typed/src/collection.rs` (`LAYOUTS`), `crates/forms` (sending), `docs/design/forms.md`.
