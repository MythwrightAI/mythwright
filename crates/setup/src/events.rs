//! What is said of the setups a factory keeps (`crate::setups`): that one
//! was saved or taken away, said in the write that keeps it, in the
//! factory's own journal for good (`journal::HERE`), and heard by
//! whoever may read projects. It carries no rows: whoever is to show them
//! reads them again.

use behaviour::EventSpec;
use behaviour::ValueType::*;

pub fn events() -> Vec<EventSpec> {
    let all = vec![
        EventSpec::new(
            "project.setup.saved",
            "A setup new projects may be set up with was saved: rows of blueprints, under a name, or as the factory's default.",
        )
        .field("name", String, "what it is called; `default` for the factory's default for new projects")
        .field("rows", Int, "how many rows it has")
        .field("by", String, "who saved it, as an actor"),
        EventSpec::new(
            "project.setup.removed",
            "A setup new projects could be set up with was taken away; the factory's default taken away is what ships again.",
        )
        .field("name", String, "what it was called")
        .field("by", String, "who took it away, as an actor"),
        EventSpec::new(
            "project.text_retired",
            "A project's own text that somebody changed is no longer run: a blueprint that ships stands in its place, or its fleet is the one that ships. Said once; the file is left.",
        )
        .field("project", String, "the project")
        .field("blueprint", String, "the text's name")
        .field("file", String, "the project's file")
        .field("says", String, "the sentence said where the project reports"),
        EventSpec::new(
            "project.begin.step",
            "One of a new project's first steps was done, as somebody asked at a door or a process asked: a project begun from a brief, its interview started, its team proposed or applied, its workspace set up, or its building started.",
        )
        .field("action", String, "which step: `project.brief`, `interview.start`, `team.propose`, `team.apply`, `workspace.set_up` or `build.start`")
        .field("project", String, "the project")
        .field("by", String, "who asked, as an actor: the step is theirs"),
        EventSpec::new(
            "agent.slot.set_again",
            "As the daemon started, an agent's slot said otherwise of what its program may do than the instance that brings it up was applied with, and that instance was applied again as it is, so that its turns are started as it says.",
        )
        .field("slot", String, "the agent's name")
        .field("instance", String, "the instance that brings it up, applied again")
        .field("differed", List, "what the slot said otherwise: `permission`, `wall`, `reads`, `changes`, `git`, `outlives`, `web`")
        .maybe("project", String, "the project its agent is in, where it is in one")
        .maybe("run", String, "how the run that set it again ended")
        .maybe("error", String, "why it could not be applied again, where it could not; the slot is as it was"),
    ];
    behaviour::events::heard(
        all,
        &[
            ("project.setup.saved", "projects:read"),
            ("project.setup.removed", "projects:read"),
            ("project.text_retired", "projects:read"),
            ("project.begin.step", "projects:read"),
            ("agent.slot.set_again", "agents:read"),
        ],
    )
}
