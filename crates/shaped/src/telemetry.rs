//! The tables a project's telemetry is kept in (card 951, O3): its Spans, Metrics and Logs, each filled by a pipeline
//! from what the OpenTelemetry routes say of the project (`otel.<signal>.<project>`, `received::way::topic`), an
//! event's `items` each a row, known by its `id`. Each pipeline's contract is a part of the factory
//! (`telemetry/<table>.toml` of the application project), read and checked as an insight's is (`crate::insights`),
//! the project's id put where it says `{project}`.
//!
//! Apart from [`crate::insights::SHIPPED`] on purpose: nothing here is switched on with a project's insights, and no
//! project has these tables until its telemetry is turned on.

use received::way::Signal;

/// The folder of the application project the telemetry's contracts are in.
pub const FOLDER: &str = "telemetry";

/// Each table: the signal it keeps, the table it fills, and its contract as it ships.
pub const TELEMETRY: &[(Signal, &str, &str)] = &[
    (Signal::Spans, "spans", include_str!("../telemetry/spans.toml")),
    (Signal::Metrics, "metrics", include_str!("../telemetry/metrics.toml")),
    (Signal::Logs, "logs", include_str!("../telemetry/logs.toml")),
];

/// Where the contract of the telemetry table `table` is, as a part.
pub fn path_of(table: &str) -> String {
    format!("{FOLDER}/{table}.toml")
}

/// Whether `path` is a telemetry table's contract.
pub fn is_telemetry(path: &str) -> bool {
    path.strip_prefix(FOLDER)
        .and_then(|rest| rest.strip_prefix('/'))
        .and_then(|rest| rest.strip_suffix(".toml"))
        .is_some_and(|name| TELEMETRY.iter().any(|(_, table, _)| *table == name))
}
