//! `help desktop`, `help client` and `help install`: the window opened by one
//! word, where a client comes from now that the product ships none, and the
//! package for Windows put in place once so that the word is found.

pub fn topic(name: &str) -> Option<String> {
    let (cli, id, product) = (brand::CLI, brand::ID, brand::DISPLAY);
    Some(match name {
        "desktop" => format!(
            "\
{cli} desktop [--wsl | --here] [--url ADDRESS] [--link LINK] [--system-frame] [--no-start]

Opens {product}'s window and returns at once: the window's program, found
beside this `{cli}` (in the unpacked package, or the installed copy) or else
in the installed copy's folder, started on its own and told what this was
told. It says which program it started and what onto. The window is the
client's, installed with it (`{cli} help client`): {product} ships
neither.

On Windows, told nothing of which factory, it opens onto the one in WSL
where WSL is there (`wsl.exe`) and no factory has been set up on Windows
(its data folder, `%LOCALAPPDATA%\\{id}`, is not there): it starts no daemon
on Windows, opens http://127.0.0.1:7700, which WSL passes through to
Windows, and signs in by a link it asks WSL's own `{cli}` for, as `{cli} open
--link` makes one there. Where a factory has been set up on Windows, it
opens onto that one, starting its daemon where it is not running.

  --wsl             onto the factory in WSL, whatever is set up on Windows
  --here            onto a factory on this machine, starting its daemon where
                    it is not running; never WSL's
  --url ADDRESS     onto the daemon at ADDRESS (with --wsl, WSL's at ADDRESS)
  --link LINK       at a link `{cli} open --link` printed, signed in by it,
                    within a minute; given alone
  --system-frame    the system's own title bar in place of the window's
  --no-start        start no daemon: where none answers, the window says so

On Linux and macOS it opens the window as running the window's program
does, with what it was given. Where nothing is answering in WSL the window
says so as it ends. Once `{cli} install` has put the package for Windows in
place, `{cli} desktop` in any PowerShell opens it (`{cli} help install`)."
        ),
        "client" | "clients" => format!(
            "\
{product} ships no client: the daemon and `{cli}` do everything, and every
route of the API is sent by a command (`{cli} help api`). A client is a
program of its own that speaks to the API and follows the events, put
beside the factory and served by it at its address.

The client is a repository of its own, kept in a folder called
`{id}-client` beside {product}'s repository. `cargo xtask install`
builds it there (`npm run build`, which runs its `./build`, where its `npm
ci` is done) and copies its `dist` into the installed copy's `ui`;
`--desktop` builds the window there too. `--client DIR` names another
folder. Where there is none, the install says so and leaves whatever
client was installed before as it is.

The classic client, the one {product} served until it shipped none, is
installed only by naming it, while it is still used: `cargo xtask install
--client ../{id}-classic-client`.

The daemon serves, in this order: the folder `{cli} up --ui DIR` names, the
`ui` folder beside its program, and, for a program run from its checkout,
the client built beside that checkout. With none, the address answers a
page that says so, and `{cli} status` says it too."
        ),
        "install" => format!(
            "\
{cli} install

On Windows, run once from the unpacked package (in PowerShell, in the
folder the zip unpacks to, as `cd {id}-<version>-windows-x86_64; .\\{cli}.exe
install`): the folder this `{cli}.exe` is in, with the window, its
`WebView2Loader.dll`, the client and the packages, is copied to
`%LOCALAPPDATA%\\Programs\\{id}`, where a copy `cargo xtask install` makes
goes; `{cli}.cmd`, which runs that copy, is put in
`%USERPROFILE%\\.local\\bin`; and that folder is added to your own Path (not
the machine's) where it is not there already. A PowerShell opened from then
on runs `{cli}` by name, and `{cli} desktop` opens the window.

Run again from a newer package, it puts that one in place. Where the copy
there is running (a factory or its window started from it), it says so and
changes nothing: stop it (`{cli} down`, and close the window) first. The
data is kept elsewhere (`%LOCALAPPDATA%\\{id}`), and stays as it is.

On Linux and macOS it says that a copy is installed from source with `cargo
xtask install`, or the package is run where it was unpacked."
        ),
        _ => return None,
    })
}
