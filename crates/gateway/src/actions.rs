//! Actions for starting, finding and stopping instances of behaviours of
//! their own, and for choosing the device one is started on.
//!
//! A step sent to another device does one piece of work there and returns.
//! Something that must stay running on that device (a service, a router)
//! needs an instance *there* to own it, so the way to host on another
//! device is to start a behaviour on it: a decision `instance.start` with
//! `device`. Used without `device` it starts an independent instance on
//! this one. Which device, when it is to be wherever there is room, is
//! `device.pick` ([`crate::place`]).

use behaviour::ActionSpec;

use behaviour::ValueType as T;
use runner::{ActionError, Apply, ProcessFilter, Registry, RunStatus};
use serde_json::{Value, json};

use crate::Gateway;
use crate::place::Asked;

pub(crate) fn register(registry: &mut Registry, gateway: Gateway) {
    let fleet = gateway.clone();
    registry.add_fn(
        ActionSpec::new(
            "device.list",
            "How this device and each device of its fleet stands: what it has free, and how busy it is.",
        )
        .capability("fleet:read")
        .output(
            "devices",
            "each with `device`, `here`, `connected`, `os`, `arch`, `cpus`, `load1`, `free_mem_mb`, \
             `free_disk_mb`, `instances`, and `picked`, how many pieces of work were picked for it lately",
        )
        .idempotent(),
        move |_, _| {
            let fleet = fleet.clone();
            Box::pin(async move { Ok(json!({ "devices": fleet.standing().await? })) })
        },
    );
    registry.add_fn(
        ActionSpec::new(
            "device.pick",
            "Choose a device with room for a piece of work: of those that have what is asked, the least busy \
             for its size. What it chooses is counted against that device for a short while, so that work \
             asked for together is spread.",
        )
        .arg("mem_mb", T::Int, "how much memory it must have free")
        .arg("disk_mb", T::Int, "how much disk it must have free")
        .arg("cpus", T::Int, "how many processors it must have")
        .arg("os", T::String, "the system it must run, as `device.list` says it")
        .arg("arch", T::String, "the processor it must have, such as `x86_64` or `aarch64`")
        .arg("among", T::List, "only these devices, by name")
        .arg("here", T::Bool, "whether this device itself will do (default: true)")
        .capability("fleet:read")
        .output("device", "its name, to give to `device:`")
        .output("here", "whether it is this device")
        .output("free_mem_mb", "how much memory it said it had free")
        .output("cpus", "how many processors it has")
        .output("load1", "its load over the last minute")
        .output("considered", "how many devices were asked about")
        .idempotent(),
        move |_, args| {
            let gateway = gateway.clone();
            Box::pin(async move {
                let number = |key: &str| args.get(key).and_then(Value::as_u64).unwrap_or(0);
                let word = |key: &str| {
                    args.get(key).and_then(Value::as_str).filter(|word| !word.is_empty()).map(str::to_string)
                };
                let asked = Asked {
                    mem_mb: number("mem_mb"),
                    disk_mb: number("disk_mb"),
                    cpus: number("cpus") as usize,
                    os: word("os"),
                    arch: word("arch"),
                    among: args.get("among").and_then(Value::as_array).map(|among| {
                        among.iter().filter_map(|name| name.as_str().map(str::to_string)).collect()
                    }),
                    here: args.get("here").and_then(Value::as_bool).unwrap_or(true),
                };
                let (chosen, considered) = gateway.pick(&asked).await?.map_err(ActionError::new)?;
                Ok(json!({
                    "device": chosen.device,
                    "here": chosen.here,
                    "free_mem_mb": chosen.free_mem_mb,
                    "cpus": chosen.cpus,
                    "load1": chosen.load1,
                    "considered": considered,
                }))
            })
        },
    );
    registry.add_fn(
        ActionSpec::new(
            "instance.start",
            "Start a blueprint as an instance of its own, or apply again the one it started before.",
        )
        .making("an instance of its own of the blueprint", "blueprint")
        .required("blueprint", T::String, "the blueprint's name, as known on the device this runs on")
        .arg("params", T::Object, "its parameters")
        .arg("key", T::String, "which instance this is; applying again with the same key updates it")
        .arg("wait", T::Bool, "wait for its steps to finish (default: true)")
        // Asked of whoever runs the step by the blueprint's name as it is applied (`Engine::apply_once`).
        .applying()
        .output("instance", "the instance's id")
        .output("status", "how its run ended, when waited for")
        .output("outputs", "what its run produced")
        .idempotent(),
        |cx, args| {
            Box::pin(async move {
                let text = |key: &str| args.get(key).and_then(Value::as_str).filter(|text| !text.is_empty());
                let name = text("blueprint")
                    .ok_or_else(|| ActionError::new("give `blueprint`, the name of the blueprint to start"))?
                    .to_string();
                let engine = cx.engine().clone();
                // A step asks, and nobody: a text of the project's own is
                // one the instance this step is of may run.
                let request = Apply {
                    supervisor: None,
                    behaviour: name,
                    source: None,
                    params: args.get("params").and_then(Value::as_object).cloned().unwrap_or_default(),
                    key: text("key").map(str::to_string),
                    parent: None,
                    target: None,
                    project: cx.project().map(str::to_string),
                    principal: cx.principal().clone(),
                    force: false,
                    // What this step is measured with, what it starts is.
                    labels: cx.labels().clone(),
                    // Under the environment of the instance that asks.
                    environment: None,
                };
                let applied = engine.apply_within(request, cx.process()).await?;
                let mut out = json!({
                    "instance": applied.instance,
                    "created": applied.created,
                    "changed": applied.changed,
                    "device": engine.journal().device(),
                });
                let wait = args.get("wait").and_then(Value::as_bool).unwrap_or(true);
                if let (true, Some(run)) = (wait, &applied.run) {
                    let finished = tokio::select! {
                        finished = engine.wait_run(run) => finished?,
                        () = cx.cancel().cancelled() => return Err(ActionError::cancelled()),
                    };
                    out["status"] = json!(finished.status);
                    out["outputs"] = finished.outputs.clone();
                    if finished.status != RunStatus::Ok {
                        let why = finished.error.unwrap_or_else(|| "it did not finish".to_string());
                        return Err(
                            ActionError::new(format!("`{}` failed: {why}", applied.instance)).with_data(out)
                        );
                    }
                }
                Ok(out)
            })
        },
    );

    registry.add_fn(
        ActionSpec::new(
            "instance.stop",
            "Stop an instance started with `instance.start`, and what it holds.",
        )
        .arg("instance", T::String, "its id")
        .arg("key", T::String, "or the key it was applied with")
        // Stopping is no part of applying one by its name (`run:<name>`), so it takes stopping any, as the route does.
        .capability("blueprints:run")
        .output("stopped", "whether there was anything to stop")
        .idempotent(),
        |cx, args| {
            Box::pin(async move {
                let text = |key: &str| args.get(key).and_then(Value::as_str).filter(|text| !text.is_empty());
                let engine = cx.engine().clone();
                let id = match (text("instance"), text("key")) {
                    (Some(id), _) => Some(id.to_string()),
                    (None, Some(key)) => engine
                        .processes(ProcessFilter {
                            live_only: true,
                            roots_only: true,
                            limit: 10_000,
                            ..ProcessFilter::default()
                        })
                        .await?
                        .into_iter()
                        .find(|instance| {
                            instance.key == key
                                && instance.project.as_deref().is_none_or(|p| cx.principal().opens(p))
                        })
                        .map(|instance| instance.id),
                    (None, None) => return Err(ActionError::new("give `instance` or `key`")),
                };
                match id {
                    Some(id) => {
                        engine.stop_by(&id, cx.principal()).await?;
                        Ok(json!({ "stopped": true, "instance": id }))
                    }
                    None => Ok(json!({ "stopped": false })),
                }
            })
        },
    );
    registry.add_fn(
        ActionSpec::new(
            "instance.live",
            "The instances alive in this instance's project whose key begins as asked, at its top or under \
             anything there: what each runs and what it keeps, read once.",
        )
        .required("key", T::String, "what their keys begin with")
        .capability("blueprints:read")
        .output("instances", "each with `key`, `blueprint` and `kept`, what it keeps")
        .output("count", "how many there are")
        .idempotent(),
        |cx, args| {
            Box::pin(async move {
                let key = args.get("key").and_then(Value::as_str).unwrap_or_default().to_string();
                if key.is_empty() {
                    return Err(ActionError::new("give `key`, what the keys of the instances begin with"));
                }
                let Some(project) = cx.project().map(str::to_string) else {
                    return Ok(json!({ "instances": [], "count": 0 }));
                };
                let filter =
                    ProcessFilter { live_only: true, project: Some(project), limit: 10_000, ..Default::default() };
                let mut found: Vec<Value> = cx
                    .engine()
                    .processes(filter)
                    .await?
                    .into_iter()
                    .filter(|instance| instance.key.starts_with(&key))
                    .map(|instance| json!({ "key": instance.key, "blueprint": instance.behaviour, "kept": instance.state }))
                    .collect();
                // In one order however they were read: what is decided by it is the same asked again.
                found.sort_by(|one, other| one["key"].as_str().cmp(&other["key"].as_str()));
                Ok(json!({ "count": found.len(), "instances": found }))
            })
        },
    );
}
