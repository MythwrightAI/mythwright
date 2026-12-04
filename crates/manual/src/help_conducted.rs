//! The help of `conductor`.

pub fn conductor() -> String {
    let cli = brand::CLI;
    format!(
        "{cli} conductor [<project>|@]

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
its process (`{cli} instance <id>`), whom it acts as, and how many
processes it looks after. With a project, or `@` for the factory's, it says
its conductor, what it looks after, and what of the project nothing live
looks after yet. `--json` has each as the API hands it (`GET
/api/conductors`, `GET /api/conductors/<project>`)."
    )
}
