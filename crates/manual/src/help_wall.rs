//! What `help wall` says of the program that holds a wall: which one to have,
//! and the step for a system that has it and will not let it work. Apart from
//! the rest of that topic (`help_who`), which had reached the ceiling of a file.
//!
//! `docs/install.md` (*The wall, on Linux*) says the same in the same words: a
//! change to one is made to both. The commands stand at the margin, so that
//! they can be copied: a line of `END` with a space before it ends nothing.

/// Which bubblewrap to have, and how a system is told to let it hold a wall.
pub fn holder() -> String {
    let cli = brand::CLI;
    format!(
        "Have the newest bubblewrap your system offers, with its security updates.
`bwrap --version` says which is there. CVE-2026-87766 lets a link lead
bubblewrap out to the device while it makes a wall, and version 0.12.0 mends
that. A distribution may mend an older number, so a low number alone is no
proof of the fault. Where your system has no mended one yet, the three walls
are what holds. They were played on 0.11.1, which has the fault, with programs
that put such links in the way as others started: in 5,000 starts of each kind
no file of the person's was emptied, made or shown.

Where `{cli} status` says that `/usr/bin/bwrap` is here and the system would
not let it, the system has to be told to. Ubuntu 24.04 is so as it is
installed, and the reason given is `setting up uid map: Permission denied`.
That system lets a program make a namespace of its own only where an AppArmor
profile allows it, and has none for `bwrap`. This writes one and loads it, as
root:

sudo tee /etc/apparmor.d/bwrap > /dev/null <<'END'
abi <abi/4.0>,
include <tunables/global>
profile bwrap /usr/bin/bwrap flags=(unconfined) {{
  userns,
}}
END
sudo apparmor_parser -r /etc/apparmor.d/bwrap

Then start the factory again (`{cli} down`, then `{cli} up`): it looks once, as
it starts. `{cli} status` then says that walls are held here.

Know what it gives away before you do it. Ubuntu's restriction is there to
protect the system's kernel. With this profile any program on the machine may
get such a namespace through `bwrap`, as on Ubuntu 22.04. That is yours to
choose: the factory never does this step, and never asks for root. Switching
the restriction off for the whole machine gives away more, and is not needed.

Where `{cli} status` says that the system lets `bwrap` hold one wall and no wall
within a wall, Ubuntu's own profile for `bwrap` may be loaded: it allows one,
and a program here is held by three. Unload it and keep it from being loaded
again, then write and load the one above in its place:

sudo ln -sf /etc/apparmor.d/bwrap-userns-restrict /etc/apparmor.d/disable/
sudo apparmor_parser -R /etc/apparmor.d/bwrap-userns-restrict

You need both blocks, in either order: after this one alone, no wall holds at
all. Then start the factory again, as above."
    )
}
