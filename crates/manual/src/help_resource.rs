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

/// The help of `tree`.
pub fn tree() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} tree <workspace>
{cli} tree <workspace> folder <name...> [--in <folder>] [--before <node>]
{cli} tree <workspace> name <folder> <name...>
{cli} tree <workspace> move <node>... [--in <folder>] [--before <node>]
{cli} tree <workspace> link <address> [--in <folder>] [--before <node>]
{cli} tree <workspace> unlink <address>

How a workspace is arranged in the side panel, above each resource group's
own outline: its resource groups (`project:<id>`), its own pages
(`page:<id>`) and channels (`channel:<id>`), folders of its own (`w1`,
`w2`, ...) and links to any resource by its address (`link:<address>`,
`{cli} help resource`). A tree nobody arranged is drawn as the panel always
was; what is moved stays where it was put, and a group moved to another
workspace is drawn there.

With nothing after it, it prints the tree as you may see it: a link to
what you may not read is left out, and naming one is answered as nothing
there. Each change is one operation, made against what the tree drew at
its top: `folder` makes one (its id said back), `name` calls a folder
something else, `move` puts nodes into a folder (`--in`) or at the top,
before another (`--before`) or at the end, `link` puts a link to a
resource of anywhere, and `unlink` takes one out, leaving what it named as
it was. A link to something gone for good is said under the tree, to
unlink. Changing it takes what placing a project in a workspace takes
(`projects:write`). `--json` has it as the API hands it (`GET` and `POST
/api/workspaces/<id>/tree`)."
    )
}
