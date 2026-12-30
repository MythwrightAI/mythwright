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
            "project.fleet_left",
            "A fleet an upgrade left on older stages was not arranged again: whoever holds it may not do all that takes, or it was refused, and it goes on as it was; or its arranging failed. Said at each start it is so; its channel is told once for each reason. Neither is told why a run failed, nor what the holder lacks.",
        )
        .field("project", String, "the project")
        .field("fleet", String, "the fleet, by its instance's id: what somebody applies again to arrange it")
        .field("why", String, "which of these it was, in a sentence")
        .maybe("run", String, "the run that failed, which says why to whoever may read it; nothing where none began")
        .field("moved", List, "the stages moved to this version before it failed, or moving once what they have in hand is done, by title")
        .field("left", List, "the older stages that were not, by title; both are empty where nothing was applied")
        .field("says", String, "the sentence said where the project reports, with what to do"),
        EventSpec::new(
            "project.begin.step",
            "One of a new project's first steps was done, as somebody asked at a door or a process asked: a project begun from a brief, its interview started, its team proposed or applied, its workspace set up, or its building started.",
        )
        .field("action", String, "which step: `project.brief`, `interview.start`, `team.propose`, `team.apply`, `workspace.set_up` or `build.start`")
        .field("project", String, "the project")
        .field("by", String, "who asked, as an actor: the step is theirs"),
        EventSpec::new(
            "agent.slot.set_again",
            "At startup or after a fleet row changed, the factory reapplied the agent’s settings because its slot differed.",
        )
        .field("slot", String, "the agent's name")
        .field("instance", String, "the instance that brings it up, applied again")
        .field("differed", List, "the program settings that differed, by name")
        .maybe("row", String, "the fleet row whose change set the agent back to its settings")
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
            ("project.fleet_left", "projects:read"),
            ("project.begin.step", "projects:read"),
            ("agent.slot.set_again", "agents:read"),
        ],
    )
}
