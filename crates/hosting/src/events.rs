//! The events hosting emits: what becomes of a service and of a router, and
//! which folders of this machine are read from a table.

use behaviour::{EventSpec, ValueType::*};

pub fn events() -> Vec<EventSpec> {
    let service = |topic: &str, summary: &str| {
        EventSpec::new(topic, summary).field("service", String, "the service's name")
    };
    let router = |topic: &str, summary: &str| {
        EventSpec::new(topic, summary).field("router", String, "the router's name")
    };
    let terminal = |topic: &str, summary: &str| {
        EventSpec::new(topic, summary)
            .field("terminal", String, "which terminal")
            .field("session", String, "the opening session's public identifier")
            .maybe("project", String, "the project it opened in")
            .field("folder", String, "the starting folder")
            .field("walled", Bool, "whether the shell ran behind a wall")
    };
    let all = vec![
        terminal("terminal.opened","A person opened a terminal."),
        terminal("terminal.closed","A terminal ended.").field("reason",String,"why it ended"),
        service("service.started", "A service's program was started.")
            .maybe("pid", Int, "the program's process")
            .maybe("port", Int, "the port it was told to listen on"),
        service("service.healthy", "A service answered its health check, or has none to answer."),
        service("service.unhealthy", "A service stopped answering its health check.").field(
            "reason",
            String,
            "what the check found",
        ),
        service("service.exited", "A service's program ended by itself.")
            .maybe("code", Int, "the code it ended with, where there was one")
            .maybe("while", String, "what it was in the middle of, when that says more"),
        service("service.restarting", "A service that ended is to be started again.")
            .field("attempt", Int, "which restart this is")
            .field("in_ms", Int, "how long until it is started"),
        service("service.stopped", "A service was stopped, as it was asked to be."),
        service("service.failed", "A service was given up on.").field("reason", String, "why"),
        router("router.listening", "A router began listening.")
            .field("host", String, "the address it listens on")
            .field("port", Int, "the port it listens on"),
        router("router.routed", "A router was told where to send new connections.").field(
            "backends",
            List,
            "each backend and its share",
        ),
        router("router.failed", "A router could not be brought back at start.").field("error", String, "why"),
        EventSpec::new(
            "secret.set",
            "A secret was set, or set again. Its name is said and never what it is.",
        )
        .field("name", String, "the secret's name")
        .field("by_name", String, "who set it"),
        EventSpec::new("secret.removed", "A secret was taken away.")
            .field("name", String, "the secret's name")
            .field("by_name", String, "who took it away"),
        EventSpec::new(
            "system.folders",
            "The folders of this machine whose files are read from a table were changed: one added, given another \
             reader, or taken off.",
        )
        .field("folders", List, "every folder now, each with who reads its files (a scope, or `group:<id>`)"),
        EventSpec::new(
            "system.runs",
            "Whoever started the factory said whether it runs programs on its own machine, and it was not what it \
             was: `nothing` refuses every one, or sends a step's to a linked device; `here` runs them again.",
        )
        .field("runs", String, "`here` or `nothing`"),
        EventSpec::new(
            "system.memory",
            "How much of this machine's memory what the factory starts may use was said anew: an amount (`12 GB`), \
             `usual` or `none`, for everything together and for each thing it starts.",
        )
        .field("all", String, "for everything the factory starts")
        .field("each", String, "for each thing it starts, with what that starts")
        .field("on_failure", String, "whether to refuse new work or warn"),
        EventSpec::new("memory.unheld", "A memory limit could not be verified.")
            .field("reason", String, "what failed and why")
            .field("on_failure", String, "whether to refuse new work or warn"),
        EventSpec::new(
            "memory.ended",
            "A program the factory started was ended for lack of memory: what it was started for went past its \
             limit, or everything the factory started went past the one for all.",
        )
        .field("part", String, "what it was started for: `turn`, `step`, `service` or `program`")
        .field("name", String, "whose it was: the agent, the step, the service")
        .maybe("turn",String,"the turn whose program was ended")
        .maybe("project", String, "its project, where it was for one")
        .field("said", String, "what was ended, why, and what to do about it, as a sentence"),
        EventSpec::new("system.degraded", "Something this device does less well than it could.")
            .field("what", String, "what it is")
            .field("reason", String, "why it is so here")
            .field("effect", String, "what is different because of it"),
        EventSpec::new("device.sample", "How loaded this device is.")
            .field("host", String, "its name")
            .field("os", String, "its system")
            .field("arch", String, "its processor")
            .field("cpus", Int, "how many processors")
            .field("total_mem_mb", Int, "its memory")
            .field("free_mem_mb", Int, "how much of that is free")
            // Not every system can say either: one that keeps no load
            // average says none (Windows), and a folder on no volume the
            // system lists has no room to say.
            .maybe("free_disk_mb", Int, "how much room is left on disk, where that could be determined")
            .maybe("load1", Number, "its load over the last minute, where the system keeps one")
            .passing(),
    ];
    // Who may be told of each: whoever may see this device's services.
    behaviour::events::heard(
        all,
        &[
            // Each source takes its opener or admin through own_by.
            ("terminal", behaviour::events::ANYONE),
            ("service", "fleet:read"),
            ("router", "fleet:read"),
            ("system.degraded", "fleet:read"),
            ("system.runs", "fleet:read"),
            // Where they are on the machine, which only whoever manages the factory is shown.
            ("system.folders", "admin"),
            // Whose program it was, of any project.
            ("system.memory", "admin"),
            ("memory.ended", "admin"),
            ("memory.unheld", "admin"),
            ("device.sample", "fleet:read"),
            // That there is one, by name, is known to whoever may use them.
            ("secret", "secrets:use"),
        ],
    )
}
