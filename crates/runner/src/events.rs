//! The events the conductor itself emits: what becomes of a run, a step
//! and an instance.
//!
//! Each is said once, here, with what it carries. A handler is held to
//! this when its behaviour is checked, and the conductor is held to it as
//! it runs wherever it is run to be tested (`behaviour::events`).

use behaviour::{EventSpec, ValueType::*};

pub fn events() -> Vec<EventSpec> {
    // Of a press that stopped a project's work, or started it.
    let pressed = |topic: &str, summary: &str| {
        EventSpec::new(topic, summary)
            .field("project", String, "the project")
            .field("by", String, "who pressed, as an actor")
            .field("by_name", String, "who pressed, by name")
            .maybe(
                "through",
                String,
                "what the key it was pressed through is called, where an application's was used",
            )
    };
    let run = |topic: &str, summary: &str| {
        EventSpec::new(topic, summary)
            .field("flow", String, "which flow: `main`, or a handler as `on.<name>`")
            .field("blueprint", String, "the blueprint whose flow it is")
    };
    let step = |topic: &str, summary: &str| EventSpec::new(topic, summary);
    let process = |topic: &str, summary: &str| EventSpec::new(topic, summary);
    let all = vec![
        run("run.started", "A run of a flow began. Passed on as it is said, and kept in the journal only while some instance's text hears it or waits for it."),
        run("run.resumed", "A run that was under way when the conductor stopped was taken up again. Passed on as it is said, and kept in the journal only while some instance's text hears it or waits for it."),
        run("run.failed", "A run failed. It is said just before the run says it finished. Passed on as it is said, and kept in the journal only while some instance's text hears it or waits for it.")
            .field("error", String, "why, with each step it came up through named before it")
            .maybe("reason", String, "why, alone: what the innermost step that failed said")
            .maybe("duration_ms", Int, "how long it ran"),
        run("run.finished", "A run ended, however it went. Passed on as it is said, and kept in the journal only while some instance's text hears it or waits for it.")
            .field("status", String, "`ok`, `failed` or `cancelled`")
            .maybe("duration_ms", Int, "how long it ran")
            .maybe("error", String, "why, when it did not end well")
            .maybe("ended", String, "the outcome a blueprint ended it with, where one decided it"),
        run("run.unwritten", "How a run ended, or what came of one of its steps, could not be written down, and is tried again until it is. Passed on and never kept, since the journal is what refuses. It is said once for each; the run reads as going on until it is kept, and says what it waits for (`unwritten`).")
            .field("what", String, "what could not be written: how it ended, or what came of a step")
            .field("why", String, "why the journal refused it"),
        step("step.started", "A step began, or began again. Passed on as it is said, and kept in the journal only while some instance's text hears it or waits for it.")
            .field("attempt", Int, "which try this is, from 1")
            .field("verb", String, "`do`, `call`, `spawn` or `task`")
            .field("target", String, "the action or blueprint it names")
            .field("resumed", Bool, "taken up again after the conductor stopped"),
        step("step.finished", "A step that began has ended, however it went. Said after `step.failed` or `step.cancelled`. Passed on as it is said, and kept in the journal only while some instance's text hears it or waits for it.")
            .field("attempt", Int, "which try it was")
            .field("status", String, "`ok`, `failed` or `cancelled`")
            .field("duration_ms", Int, "how long, from its first try"),
        step("step.failed", "A step failed. Passed on as it is said, and kept in the journal only while some instance's text hears it or waits for it.")
            .field("attempt", Int, "which try it was")
            .field("error", String, "why")
            .maybe("code", String, "the code the step was said to fail with, if it was")
            .maybe("timed_out", Bool, "it ran past its `timeout`")
            .maybe("tolerated", Bool, "the run goes on all the same (`allow_failure`)")
            .maybe("duration_ms", Int, "how long, from its first try"),
        step("step.retrying", "A step that failed is to be tried again. Passed on as it is said, and kept in the journal only while some instance's text hears it or waits for it.")
            .field("attempt", Int, "the try that failed")
            .field("error", String, "why it failed")
            .field("in_ms", Int, "how long until the next try")
            .field("by", String, "what asked for it: `retry`, or a `hook`"),
        step(
            "step.skipped",
            "A step was not run. Passed on as it is said, and kept in the journal only while some \
             instance's text hears it or waits for it.",
        )
        .maybe("when", String, "the `when` that did not hold"),
        step("step.cancelled", "A step was stopped before it ended, or never came to run. Passed on as it is said, and kept in the journal only while some instance's text hears it or waits for it.").maybe(
            "attempt",
            Int,
            "the try that was under way",
        ),
        step("step.waiting", "A `wait` step began waiting. Passed on as it is said, and kept in the journal only while some instance's text hears it or waits for it.")
            .maybe("event", String, "the topic it waits for")
            .maybe("ended", List, "the keys of the children it waits to have ended")
            .maybe("until", Int, "when it gives up, in milliseconds since 1970")
            .maybe("quiet", Bool, "a step that runs a command, waiting while its project's work is turned down"),
        process("instance.started", "A blueprint was applied and an instance of it began.")
            .field("blueprint", String, "the blueprint")
            .field("key", String, "its name within its project or its parent")
            .maybe("parent", String, "the instance that called or spawned it")
            .maybe("project", String, "the project it is in")
            .field("revision", String, "the text it runs"),
        process(
            "instance.unopened",
            "An instance's applier no longer opens its project (decision 0012): it hears nothing more of it, and its \
             steps act there as somebody who does not, until they open it again or it is applied again as somebody who \
             does. Said once each time, as the first step or event finds it so. Heard by whoever manages the factory.",
        )
        .field("instance", String, "the instance")
        .field("project", String, "its project")
        .field("applier", String, "who applied it, as an actor"),
        process("instance.read_failed", "The runner could not check whether an instance is still alive and treats it as present.")
            .field("id", String, "the instance it looked for")
            .field("error", String, "why the read failed"),
        process("instance.active", "An instance's steps ended well and it stays, listening.").field(
            "outputs",
            Object,
            "what its blueprint gives out",
        ),
        process(
            "instance.finished",
            "An instance has ended, however it did: its steps went well and it had nothing to stay for, or it \
             failed, or it was stopped. Said after `instance.failed` or `instance.stopped`.",
        )
        .field("status", String, "`done`, `failed` or `stopped`")
        .maybe("key", String, "what it was called by whatever started it: for a child, what its step said with `as`")
        .maybe("outputs", Object, "what its blueprint gives out, when its steps went well")
        .maybe("error", String, "why, when it failed")
        .maybe("supervisor", String, "the instance that looks after it, where one does"),
        process("instance.failed", "An instance's first run failed, or it could not be taken up again.")
            .field("error", String, "why, with each step it came up through named before it")
            .maybe("reason", String, "why, alone: what the innermost step that failed said")
            .maybe("called_by", String, "the instance whose step called it and is waiting: its failure is that step's too")
            .maybe("let_be", Bool, "the step that called it lets it fail (`allow_failure`) or may (`on_fail`), so it may go no further up")
            .maybe("run", String, "the run whose steps failed, where it was one"),
        process("instance.stopped", "An instance was stopped.").field("blueprint", String, "the blueprint").field(
            "why",
            String,
            "`asked`, by somebody or by a step that says so; `parent`, what it was started under ended; `restarted`, it keeps nothing as it goes and the conductor was started again; `retired`, it is a project's own text that is no longer run, and what it started went on as the project's own, or a blueprint that is retired, whose work was carried to what stands in its place; `withdrawn`, the key it was applied with was withdrawn",
        ),
        process("instance.updated", "An instance came to run another text, or other params. Nothing said after this is handled by the text from before.")
            .field("blueprint", String, "the blueprint")
            .field("revision", String, "the text it runs now")
            .field("from", String, "the text it ran before")
            .maybe("in_place", Bool, "it took the text where it was; nothing ran again")
            .maybe("carried", Bool, "it was carried over by the text's `on_update`")
            .maybe("upgraded", Bool, "it was carried over, as the conductor started, to the blueprint that took its text's place"),
        process("instance.labelled", "A person added to the labels of an instance (a process), or took from them.")
            .field("labels", List, "its labels now: its blueprint's, with what was added and without what was taken")
            .field("added", List, "what was added to them")
            .field("removed", List, "what was taken from them"),
        process("instance.update_failed", "An instance could not take what was applied over it.")
            .field("error", String, "why")
            .field("kept", String, "the text it goes on running"),
        process("instance.call_kept", "A step went on with another text of a blueprint than the one now there.")
            .field("blueprint", String, "the blueprint that was called")
            .field("key", String, "the child's name")
            .field("error", String, "why: what is wrong with the text there now, or that nobody vouched for it")
            .field("kept", String, "the text that was used"),
        process("instance.state", "An instance's state changed.").open(),
        EventSpec::new("handler.paused", "A handler reached its pause. Other handlers or runs of the instance may still be at work.")
            .field("handler", String, "its name"),
        EventSpec::new("handler.failed", "A handler could not start listening.")
            .field("handler", String, "its name")
            .field("error", String, "why"),
        EventSpec::new(
            "handler.held",
            "A handler met the hold on new work, as the daemon drains to stop: it begins and asks nothing, and what \
             set it off is left for the next start.",
        )
        .field("handler", String, "its name")
        .field("waits", String, "what it was to do: `run`, a run begun; `poll`, its source asked"),
        EventSpec::new(
            "handler.runaway",
            "An event was not handled: it was at the end of a long chain of events, each said while the one \
             before was being handled, in a short time.",
        )
        .field("handler", String, "the handler that did not take it")
        .field("topic", String, "the event's topic")
        .field("seq", Int, "its place in the journal")
        .field("depth", Int, "how many events deep in the chain it was")
        .field("within_ms", Int, "how long the chain had been going")
        .field("error", String, "what happened and what to do about it, in a sentence"),
        EventSpec::new("hook.failed", "A hook could not be done.")
            .field("action", String, "what it was to do")
            .field("error", String, "why"),
        EventSpec::new("poll.failed", "What a handler asks on a timer could not be asked.")
            .field("handler", String, "its name")
            .field("error", String, "why"),
        EventSpec::new("log.line", "A line something printed.")
            .field("stream", String, "`stdout` or `stderr`")
            .field("text", String, "the line")
            .maybe("service", String, "the service that printed it")
            .passing(),
        EventSpec::new("system.profile", "The variables of this profile, the copy of the factory, were changed.")
            .field("set", List, "the names newly set")
            .field("changed", List, "the names given another value")
            .field("removed", List, "the names taken away")
            .maybe("by", String, "who did it, as an actor")
            .field("by_name", String, "who did it, by name"),
        EventSpec::new(
            "system.logs",
            "How long the detail of runs' steps is kept, where their output is written, or how much of what each was \
             handed is kept once it has ended, or when a step is stuck, was said.",
        )
            .maybe("days", Int, "for how many days, where it is said; nothing for ever")
            .maybe("was", Any, "what was said before: days, a folder, or bytes")
            .maybe("folder", String, "where runs' steps write, where it is said; nothing for the data folder")
            .maybe("received_kept", Int, "how many bytes of what each step was handed are kept once it has ended, where it is said")
            .maybe("stuck_after", Int, "how many times its usual time a step may take before it is said to be stuck, where it is said")
            .field("by", String, "who said so, as an actor")
            .field("by_name", String, "who said so, by name"),
        EventSpec::new(
            "system.logs.let_go",
            "What runs' steps printed and what the runner said of them as they went, older than the factory keeps, \
             was let go of. What runs came to is kept.",
        )
        .field("before", Int, "what was last written before this went, in milliseconds since 1970")
        .field("days", Int, "how many days the factory keeps it")
        .field("events", Int, "how many events went")
        .field("files", Int, "how many files of steps went")
        .field("bytes", Int, "how many bytes those held")
        .maybe("held", String, "what was kept for being owed, in a sentence"),
        pressed(
            "project.holding",
            "The work of a project was stopped for a while: nothing new begins for it, and what it has in hand is being \
             cut and kept, or let finish. Said again where terminate is pressed over a safe stop.",
        )
        .maybe("until", Int, "until when, where it was said, in milliseconds since 1970")
        .field("how", String, "`terminate`, which cuts what is at work, or `safe`, which lets it finish"),
        pressed("project.held", "Nothing of a project's work is in hand any more: it was stopped, and is kept.")
            .maybe("until", Int, "until when, where it was said, in milliseconds since 1970")
            .field("ended", List, "what was ended where it was, each in words"),
        pressed(
            "project.quiet",
            "The work of a project was turned down while an application is in use, or its time moved on: commands \
             wait, and its programs run at a low priority.",
        )
        .field("until", Int, "when it is back on by itself, in milliseconds since 1970"),
        pressed("project.quiet_over", "The work of a project that was turned down is back on.")
            .field("pressed", Bool, "whether somebody had it back on, rather than its time coming"),
        pressed("project.going_on", "A project's work is starting again. `project.back_on` or `project.start_failed` follows.")
            .field("held_ms", Int, "how long it was stopped")
            .field("cut", Bool, "whether it had come to being stopped, rather than being started while it was being stopped"),
        pressed("project.start_failed", "A project's work could not start and remains stopped.")
            .field("error", String, "why the start failed and what to do next"),
        pressed(
            "project.back_on",
            "A project's work has started again. Its state is `on`, or `quiet` if it is still turned down.",
        ),
    ];
    // What is said of a project's environments is said where they are kept
    // (`environments::events`).
    let all = all.into_iter().chain(environments::events::events()).collect();
    // Who may be told of each: whoever may read behaviours, their instances
    // and their runs, which is what all of these are about.
    behaviour::events::heard(
        all,
        &[
            ("run", "blueprints:read"),
            ("step", "blueprints:read"),
            ("instance", "blueprints:read"),
            ("instance.unopened", "admin"),
            ("instance.read_failed", "admin"),
            ("handler", "blueprints:read"),
            ("hook", "blueprints:read"),
            ("poll", "blueprints:read"),
            ("log", "blueprints:read"),
            ("system.profile", "blueprints:read"),
            ("system.logs", "blueprints:read"),
            ("project", "projects:read"),
        ],
    )
}

impl crate::Engine {
    /// Whether an instance acting as `who` is told of `event`: whether
    /// `who` holds what reading the thing it is about takes, as a caller
    /// of the routes would have to. What the instance or anything it
    /// started said is its own to hear whatever it holds.
    pub async fn hears(&self, who: &kernel::Principal, process: &str, event: &kernel::Event) -> bool {
        // What an event says hearing it takes is held to first, and for
        // everybody: it was said of something kept from those without it;
        // and, for whoever opens less than everything, whose it is by who
        // opens what (decision 0012), read here, where it can be waited
        // for, of one said by an instance that is no longer in hand. What
        // they open is what they open now, and never what was recorded: a
        // handler that hears the whole factory would otherwise carry what
        // is said in a project they were taken off into one they open.
        let now = self.recorded_now(who);
        self.hears_again(&now, process);
        if !self.told(&now, event).await {
            self.say_unheard(&now, process, event).await;
            return false;
        }
        if self.may_hear(who, &event.topic) {
            return true;
        }
        match event.source.instance.as_deref() {
            // Asked of the conductor that keeps the instance: what is
            // under it is that one's too.
            Some(from) => self.keeper(process).await.is_within(from, process).await,
            None => false,
        }
    }

    /// Whether what `event` says of itself, and whose it is, lets `who` be told of it.
    pub(crate) async fn told(&self, who: &kernel::Principal, event: &kernel::Event) -> bool {
        // Read here only where the event is asked for by the process that said it: of one that says its channel or its
        // workspace, the journal answers.
        match (who.opens.every(), journal::by_process(event)) {
            (false, Some(_)) => {
                let whose = match self.whose(event).await {
                    Some(project) => journal::Whose::Project(project),
                    None => journal::Whose::Factory,
                };
                self.journal().may_tell_of(who, event, &whose)
            }
            _ => self.journal().may_tell(who, event),
        }
    }

    /// Whether `who` may be told of an event of this topic at all.
    pub fn may_hear(&self, who: &kernel::Principal, topic: &str) -> bool {
        let described = self.registry().own_events().iter().find(|spec| spec.topic == topic);
        let scope = behaviour::events::scope_to_hear(described, topic);
        scope == behaviour::events::ANYONE || who.can(scope)
    }
}
