//! The `shell` action: run a command, capture what it prints, report how it ended.

use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;

use behaviour::ActionSpec;

use behaviour::ValueType as T;
use kernel::{BoxFut, Fields};
use runner::{Action, ActionCx, ActionError, ActionResult};
use serde_json::{Value, json};

use crate::Hosting;
use crate::proc::{KillOnDrop, Launch, Proc, Tail};
use crate::wall::refused;
use crate::without::{KEPT, Without};

/// Lines of each stream kept for the step's output; the step log rotates separately.
const KEEP_LINES: usize = 40;

/// What `cli` means, said the same wherever a command is described.
pub(crate) const CLI_ARG: &str =
    "arguments for this program's own command line, run without a shell: what `$FACTORY_CLI` is to a script";

/// What `cwd` means, said the same of a step and of a service.
pub(crate) const CWD_ARG: &str = "directory to run in, relative to the project: one in the project's folder, or one \
                                  that the project's setting `command-wall` shows its commands";

pub(crate) struct Shell {
    spec: ActionSpec,
    hosting: Hosting,
}

impl Shell {
    pub fn new(hosting: Hosting) -> Self {
        let spec = ActionSpec::new("shell", "Run a command and wait for it to finish.")
            .sendable()
            .runs("run")
            .runs("cmd")
            .runs("cli")
            .arg("run", T::String, crate::script::RUN_ARG)
            .arg("cmd", T::List, "a program and its arguments, run without a shell")
            .arg("cli", T::List, CLI_ARG)
            .arg("cwd", T::String, CWD_ARG)
            .arg("env", T::Object, "extra environment variables")
            .arg("clear_env", T::Bool, "start from an almost empty environment")
            .arg("output_bytes", T::Int, "bytes to keep per command output file (default 16 MiB), oldest lines left out first")
            .arg("ok_codes", T::List, "exit codes that count as success (default: just 0)")
            .arg(
                "stop_after",
                T::String,
                "how long it may run, as `20m`: past that it is stopped, and fails saying so (`stopped`) with what it \
                 had printed",
            )
            .capability("shell")
            .output("code", "the exit code")
            .output("stdout", "the last lines of standard output")
            .output("stderr", "the last lines of standard error")
            .output("incomplete", "true if older output was left out or a file could not be read in full")
            .output("duration_ms", "how long it ran")
            .output("memory", "where the system ended a program for lack of memory, why")
            .output("stopped", "where it ran past `stop_after` and was stopped: that time, as it was said");
        Self { spec, hosting }
    }
}

impl Action for Shell {
    fn spec(&self) -> &ActionSpec {
        &self.spec
    }

    fn run(&self, cx: ActionCx, args: Fields) -> BoxFut<'static, ActionResult> {
        let hosting = self.hosting.clone();
        Box::pin(async move {
            // None at all where the factory runs none itself: a step sent nowhere else was refused before it came here
            // (`runner::Remote::placed`), and this is one that names this device.
            hosting.may_start("this step's program", &crate::elsewhere::sent()).map_err(ActionError::new)?;
            // Its project's folder is not moved while its program runs there.
            let (_, _use) = cx.workdir_in_use("shell").await;
            // Behind a wall unless it is the factory's own, or its log says why not (`crate::fenced`).
            let fence = hosting.fence(cx.principal(), cx.project()).await.map_err(ActionError::new)?;
            let fenced = fence.walled(|said| cx.log('s', said));
            let tag = tag(&cx);
            let mut again = 0;
            loop {
                let launch = launch_from(&cx, &args, &hosting, &tag, fenced.as_ref())?;
                let proc = launch.start()?;
                hosting.owns(proc.pid, step_owner(&cx));
                // From here on a restart can find the process again.
                let without = launch.walled.as_ref().and_then(|held| held.without.clone());
                let mut saved = proc.saved();
                if let Some(without) = &without {
                    saved[KEPT] = json!(without.0.to_string_lossy());
                }
                cx.checkpoint(saved).await?;
                let ended = follow(cx.clone(), args.clone(), proc, &hosting, without).await;
                // Its wall was never whole, for something that went just then or was being changed: nothing was run.
                let Some(lost) = lost(&launch, &ended) else { return ended };
                if again == refused::AGAIN {
                    return Err(ActionError::new(refused::why_left("This command", &lost)));
                }
                again += 1;
                cx.log('s', &format!("{}. It is started again", refused::why("This command", &lost)));
            }
        })
    }

    fn resume(&self, cx: ActionCx, args: Fields, saved: Value) -> BoxFut<'static, ActionResult> {
        // Ended as its project's work was held: run again from its start, now that that goes on.
        if crate::holding::was_cut(&saved) {
            cx.log('s', "its project's work was stopped while this ran: run again from its start");
            return self.run(cx, args);
        }
        let hosting = self.hosting.clone();
        Box::pin(async move {
            let (_, _use) = cx.workdir_in_use("shell").await;
            let Some(proc) = Proc::adopt(&saved, hosting.watch()) else {
                return Err(ActionError::new(
                    "was interrupted by a restart and its process could not be found again",
                ));
            };
            cx.log('s', &format!("picked up process {} after a restart", proc.pid));
            hosting.owns(proc.pid, step_owner(&cx));
            let mark = hosting.wall_mark(&tag(&cx));
            let ended = follow(cx, args, proc, &hosting, Without::kept(&saved)).await;
            // What the daemon that started it would have taken away.
            let _ = std::fs::remove_dir_all(mark);
            ended
        })
    }
}

/// What a step's files are called, in the folder for what runs here.
fn tag(cx: &ActionCx) -> String {
    format!("{}.{}.{}", cx.run(), cx.step(), cx.attempt())
}

/// What was in the way as a command was being started, where that is why it ended as it did and it never began
/// ([`refused`]): asked whatever codes count as its success, since what ended was not it.
fn lost(launch: &Launch, ended: &ActionResult) -> Option<refused::Refused> {
    let marked = launch.walled.as_ref()?.marked.as_ref()?;
    let said = match ended {
        Ok(said) => said,
        Err(err) => &err.data,
    };
    let code = said["code"].as_i64().and_then(|code| i32::try_from(code).ok());
    said["stdout"].as_str().filter(|out| out.is_empty())?;
    marked.refused(code, said["stderr"].as_str()?)
}

/// Whose a step's program is in System resources: its step's, by the
/// blueprint and the step, for its project.
fn step_owner(cx: &ActionCx) -> kernel::spent::Owner {
    let name = format!("{} · {}", cx.behaviour(), cx.step());
    kernel::spent::Owner::new(kernel::spent::Part::Step, name, cx.project())
}

/// Builds a launch from the arguments of a `shell` step, behind the wall
/// of `fenced` where it has one.
pub(crate) fn launch_from(
    cx: &ActionCx,
    args: &Fields,
    hosting: &Hosting,
    tag: &str,
    fenced: Option<&crate::fenced::Fenced>,
) -> Result<Launch, ActionError> {
    let script = args.get("run").and_then(Value::as_str).map(str::to_string);
    let list = |key: &str| -> Option<Vec<String>> {
        args.get(key).and_then(Value::as_array).map(|items| items.iter().map(kernel::text::display).collect())
    };
    let argv = match (&script, list("cmd").filter(|cmd| !cmd.is_empty()), list("cli")) {
        (Some(_), None, None) => Vec::new(),
        (None, Some(cmd), None) => cmd,
        (None, None, Some(cli)) => crate::proc::own(&cli).map_err(ActionError::new)?,
        (None, None, None) => {
            return Err(ActionError::new(
                "needs `run: <script>`, `cmd: [program, args...]` or `cli: [args...]`",
            ));
        }
        _ => return Err(ActionError::new("give one of `run`, `cmd` and `cli`, not more")),
    };
    let base = crate::fenced::working(fenced, cx.workdir(), cx);
    let cwd = match args.get("cwd").and_then(Value::as_str) {
        Some(relative) => base.join(relative),
        None => base.clone(),
    };
    if !cwd.is_dir() {
        return Err(ActionError::new(format!("the working directory {} does not exist", cwd.display())));
    }
    let mut env: BTreeMap<String, String> = cx.env().clone();
    for (key, value) in args.get("env").and_then(Value::as_object).into_iter().flatten() {
        env.insert(key.clone(), kernel::text::display(value));
    }
    // Last, so that nothing written in the step stands in for one.
    hosting.hand_over(cx.secrets(), &mut env).map_err(|err| ActionError::new(err.message))?;
    let path = env.get("PATH").cloned().or_else(|| std::env::var("PATH").ok()).unwrap_or_default();
    let walled = fenced
        .map(|fenced| hosting.held_with(fenced, &base, &cwd, &path, &[], Some(&hosting.wall_mark(tag))))
        .transpose()
        .map_err(ActionError::new)?;
    if let Some(said) = walled.as_ref().and_then(|held| held.said.as_ref()) {
        cx.log('s', said);
    }
    let output_bytes = match args.get("output_bytes") {
        None => crate::proc::TRUNCATE_AT,
        Some(value) => value
            .as_u64()
            .filter(|n| *n > 0)
            .ok_or_else(|| ActionError::new("`output_bytes` must be a positive integer"))?,
    };
    Ok(Launch {
        output_bytes: Some(output_bytes),
        script,
        argv,
        cwd,
        env,
        clear_env: args.get("clear_env").and_then(Value::as_bool).unwrap_or(false),
        address: hosting.address(),
        profile: hosting.profile(),
        dir: hosting.run_dir(),
        tag: tag.replace(['/', '\\', ':'], "_"),
        handed: cx.secrets().clone(),
        wraps: hosting.wraps(),
        walled,
        memory: hosting.memory().clone(),
        owner: step_owner(cx),
    })
}

/// Follows a process to its end, relaying its output to the step's log. One
/// of a project `without` a repository that failed for that has its log say so.
async fn follow(
    cx: ActionCx,
    args: Fields,
    mut proc: Proc,
    hosting: &Hosting,
    without: Option<Without>,
) -> ActionResult {
    let watch = hosting.watch();
    let started = cx.clock().now_ms();
    // How long it may run: a limit of the command's own, unlike a step's `timeout`, so that what it printed until it
    // was stopped is kept, and that it was stopped for its time is said apart from how any other failure ended.
    let stop_after =
        args.get("stop_after").and_then(Value::as_str).map(str::trim).filter(|said| !said.is_empty());
    let limit = match stop_after {
        Some(said) => Some(
            kernel::duration::parse(said).map_err(|why| ActionError::new(format!("`stop_after`: {why}")))?,
        ),
        None => None,
    };
    let clock = cx.clock().clone();
    let over = async move {
        match limit {
            Some(millis) => clock.sleep(Duration::from_millis(millis)).await,
            None => std::future::pending().await,
        }
    };
    tokio::pin!(over);
    let mut guard = KillOnDrop::new(proc.pid, cx.engine().clone());
    let mut tails = [Tail::command(&proc.out, 'o'), Tail::command(&proc.err, 'e')];
    let mut kept: [VecDeque<String>; 2] = [VecDeque::new(), VecDeque::new()];
    // What it said of the repository its project has not, to be told where it then fails.
    let mut met = false;
    let mut relay = |tails: &mut [Tail; 2], flush: bool| {
        for (tail, kept) in tails.iter_mut().zip(kept.iter_mut()) {
            tail.read(flush, &mut |stream, line, fresh| {
                met = met || without.as_ref().is_some_and(|without| without.met(line));
                if fresh {
                    cx.log(stream, line);
                }
                if kept.len() == KEEP_LINES {
                    kept.pop_front();
                }
                kept.push_back(line.to_string());
            });
        }
        if flush && tails.iter().any(Tail::incomplete) {
            let [out, err] = tails;
            if out.dropped > 0 || err.dropped > 0 {
                cx.log('s', &format!("Command output is incomplete. The file limit left out {} earlier bytes of stdout and {} of stderr.", out.dropped, err.dropped));
            } else {
                cx.log(
                    's',
                    "Command output is incomplete because a file shrank or could not be read in full.",
                );
            }
        }
    };
    let result = |code: Option<i32>, kept: &[VecDeque<String>; 2], tails: &[Tail; 2]| {
        let text = |lines: &VecDeque<String>| lines.iter().cloned().collect::<Vec<_>>().join("\n");
        let mut data = json!({
            "code": code, "stdout": text(&kept[0]), "stderr": text(&kept[1]),
            "duration_ms": cx.clock().now_ms() - started,
        });
        if tails.iter().any(Tail::incomplete) {
            data["incomplete"] = json!(true);
        }
        data
    };

    // Told when the output grows, then one read for whatever was written
    // before asking: in that order nothing falls between the two.
    let mut output = watch.files(&[&proc.out, &proc.err]).or_looking();
    relay(&mut tails, false);
    let code = loop {
        tokio::select! {
            code = proc.wait() => break code,
            () = output.next() => relay(&mut tails, false),
            () = cx.cancel().cancelled() => {
                proc.stop(Duration::from_secs(2)).await;
                relay(&mut tails, true);
                guard.disarm();
                proc.clean();
                return Err(ActionError::cancelled());
            }
            () = &mut over => {
                proc.stop(Duration::from_secs(2)).await;
                relay(&mut tails, true);
                guard.disarm();
                proc.clean();
                let said = stop_after.unwrap_or_default();
                let mut data = result(None, &kept, &tails);
                data["stopped"] = json!(said);
                return Err(ActionError::new(format!("ran past {said} and was stopped")).with_data(data));
            }
        }
    };
    relay(&mut tails, true);
    guard.disarm();
    proc.clean();
    // Where something of it was ended for lack of memory, how it ended says so.
    let memory = hosting.memory().ended(proc.pid);
    if let Some(memory) = &memory {
        cx.log('s', memory);
    }

    let mut data = result(code, &kept, &tails);
    if let Some(said) = &memory {
        data["memory"] = json!(said);
    }
    let ok_codes: Vec<i64> = args
        .get("ok_codes")
        .and_then(Value::as_array)
        .map(|codes| codes.iter().filter_map(Value::as_i64).collect())
        .unwrap_or_else(|| vec![0]);
    let mut why = match code {
        Some(code) if ok_codes.contains(&i64::from(code)) => return Ok(data),
        Some(code) => {
            let last = ["stderr", "stdout"]
                .into_iter()
                .find_map(|key| data[key].as_str()?.lines().last())
                .unwrap_or_default();
            let detail = if last.is_empty() { String::new() } else { format!(": {last}") };
            format!("exited with code {code}{detail}")
        }
        // Killed by a signal, or its status was lost. That is not a zero.
        None => "ended without an exit code (killed, or its status was lost)".into(),
    };
    if let Some(said) = memory {
        why.push_str(&format!(". {said}"));
    }
    if let Some(without) = without.filter(|_| met) {
        cx.log('s', &without.says());
    }
    Err(ActionError::new(why).with_data(data))
}
