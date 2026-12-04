//! The help of `conductor`.

pub fn conductor() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} conductor [<project>|@] | conductor apply [<project>|@]

What looks after what runs. Every project has a conductor of its own, and
the factory has one, `@`, for what is nobody's and for each project's
conductor. A conductor is a process like any other (`std/conductor`, under
the key `conductor`, which nothing else may be applied under), running as
itself (`conductor:<project>`, `conductor:@`): it holds no more than running
and reading blueprints and reading projects, so nothing it begins can change
anything, and being looked after changes nothing of what a process may do.

Whatever is applied at the top of a project (a board, a fleet, a table's
pipeline, an agent, something you apply yourself) is looked after by that
project's conductor from the moment it is made. What was there before the
conductors, or what something that ended looked after, is taken up by the
conductor as it next looks, which it does as it begins and as the daemon
starts; nothing is stopped, begun again or said for it.

With no project it lists each conductor, the factory's first: where it is,
its process (`{cli} process <id>`), whom it acts as, and how many
processes it looks after. With a project, or `@` for the factory's, it says
its conductor, what it looks after, and what of the project nothing live
looks after yet; and what of it failed: what is not decided yet, what
failed on its first run (never told), and what failed before it was looked
after, before conductors first ran here (never told either).

What a conductor does with what it looks after that fails: where it had
stood (its first run ended well), it is told once, in its project's channel
(its name, that it failed, and the run to open, never why) and in the inbox
of whoever applied it (with why), or the owner's where nobody holds that
now; where it never stood, or a newer one stands under its key, it is let
be. Nothing is begun again.

`conductor apply` applies a project's conductor again now (`@`, or nothing,
for the factory's), with its settings file as it stands: as that conductor,
looked after by the factory's, and with no more than it holds, whoever asks.

`--json` has each as the API hands it (`GET /api/conductors`, `GET
/api/conductors/<project>`, `POST /api/conductors/<project>/apply`)."
    )
}
