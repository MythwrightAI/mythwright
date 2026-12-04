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
  type:<name>                   a resource type (`{cli} help type`)

A resource group is what the commands call a project (`{cli} project ...`),
and its id is the resource group's. `record:shop/notes/shop-notes-3` is the
third note of `shop`, and never card 3 of a group called `shop-notes`, which
is `record:shop-notes/board/shop-notes-3`.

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
unlink. Changing it takes what placing a resource group in a workspace takes
(`projects:write`). `--json` has it as the API hands it (`GET` and `POST
/api/workspaces/<id>/tree`)."
    )
}

pub fn types() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} type list
{cli} type show <type>
{cli} type save <file>|-
{cli} type save <type> --from <group>/<table> [--says <words>]
{cli} type remove <type> [--yes]
{cli} type use <group> <type> [--yes]
{cli} type update <group> <type> [--yes]

A resource type is a table with a shape that you make once and use in any
resource group: its fields, views and buttons (`actions`), what it is
called and says, a version, and optionally a blueprint pinned as
`name@version` that keeps a table of it. The factory keeps it; where it
has an application resource group it is also the file `types/<name>.toml` there,
which you or an agent may write: a file that reads is taken, and a wrong
line is refused by its line, the kept type standing.

`save` keeps a type from its file, or from a group's table as it is
declared now (Save as type), at the type's next version. A change of a
type is a new version: a changed type that keeps its version is refused.
A type takes no name the factory itself uses for a table or a thing.
Writing one takes `projects:write` or `admin`.

`use` gives a group the type's table, owned by the type and written by
hand, and starts its blueprint there under the key `type.<name>`, as you.
`update` brings the table to the type's version: a field it no longer has
is kept, hidden and not needed, and what people added and saved is kept.
Each shows what it comes to and asks yes first (`--yes` goes on without).
Using a type takes `projects:write`, and `blueprints:run` where it has a
blueprint. Nothing but its type declares a typed table again, and its rows
are always written by hand. `remove` takes a type away and leaves its
tables, owned by it: saved again, `update` takes them up. `--json` has
each as the API hands it (`/api/types`)."
    )
}
