//! What `help code` says: a page's blocks of code, run behind the wall.

pub fn code() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} code
{cli} code on | {cli} code off
{cli} code block <page> <n> [--seconds N] [--allow open|gpu|theirs]...
{cli} code page <page>
{cli} code shown <project> [all|own]
{cli} code tests <page> [<name>]
{cli} code tests <page> <name> --file <file> | --none

A block of code on a topic's page, or in a document of a library, whose
language has a runner here has Run: the daemon writes it to a scratch folder
of its own, builds it there where its runner builds, and runs it as whoever
asked, behind the wall, with no network at all (not the daemon either), held
to a time, a memory and an output limit. What it printed, its errors, the
code it ended with and how long it took are kept with the page: the last run
of each block. Only the toolchains already on this machine are used; a
language whose tool is not here has no Run, and `{cli} code` says why.

It is off until it is turned on: `{cli} code on` installs the package that
came with the program and says the runners (a line for each language, its
limits, and how a GPU is reached), and `{cli} code off` removes it. Turning it
on or off takes what installing a package takes (`admin`); running a block
takes what using that package takes (`extensions:<package>`), and reading
the page.

A page is `topic:<id>`, or `file:<project>:<path>` for a document. A block
is counted among the page's blocks that name their language, from nought.
`code block` runs it as the page keeps it, and is how an agent checks what a
page says a block prints (as the action `code.run` does in a blueprint);
`--seconds` holds it to less time than its runner allows.

A person is asked once before a block runs where no wall is held (a factory
started with `--walls off`, Windows, macOS: `open`), before the first run
on the GPU (`gpu`), and before running a block of a page somebody else wrote
in, for each block as it is written (`theirs`). Answered in the client, or
here with `--allow`. An agent is asked nothing, and is refused where a
person would be asked about the wall or the GPU.

A block's fence may name hidden tests (`tests=rate`), run after it as one
program and counted, of which a reader is told how many passed and nothing
more. `code tests` lists a page's, or prints one whole; with `--file` it keeps
them from a file, and `--none` takes them away. Only whoever may change the
page reads or keeps them.

`code shown` says whether a project keeps the last run of each block for
whoever reads its pages (`all`, the usual) or for who ran it alone (`own`)."
    )
}
