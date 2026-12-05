Keep `[sync] when = "asked"`: the table is kept in sync with the
  file, read again each time somebody asks, and each of its rows is found
  among the table's by `[sync] key`. Say the key: the field that is
  different in every row and is what a row is known by (an id, an email),
  never one that changes.
