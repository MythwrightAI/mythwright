//! The help of `resource`.

pub fn resource() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} resource <address> [--open]

What an address names, and the page that opens it. An address says every
part of what it names outright, so that nothing is ever read out of an id:

  page:<id>                     a page, by its id (`{cli} page show` says it)
  table:<group>/<name>          a table of a resource group
  record:<group>/<table>/<id>   a row of one, by its id, whatever the id holds
  channel:<id>                  a channel
  repository:<group>            a resource group's home folder
  library:<group>/<name>        a library of its documents
  agent:<name>                  an agent
  process:<id>                  a process, by its instance's id
  project:<id>                  a resource group itself

A resource group is what the commands call a project (`{cli} project ...`),
and its id is the project's. `record:shop/notes/shop-notes-3` is the third
note of `shop`, and never card 3 of a group called `shop-notes`, which is
`record:shop-notes/board/shop-notes-3`.

It prints what the address names: its type, its group, what it is called
and the client's path of its page; `--open` opens that page in a browser,
signed in, as `{cli} open` does. What you may not read is answered as
nothing there, in the same words as an address of nothing, and an address
you hold no scope for is refused whether or not anything is there. `--json`
has it as the API hands it (`GET /api/resources/<address>`)."
    )
}
