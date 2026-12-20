# 0055: The daemon runs login shells and sends one terminal stream per page

## Status

proposed

## Date

2026-12-19

## Context

[A terminal of your own, with mw ready](topic:@-topics-1394) asks for an interactive shell in a project.
A person may have several terminals open on one page. [Decision 0050](0050-mythwright-ships-no-client.md)
leaves the client to whoever puts one beside the daemon.

## Decision

On Unix the daemon starts a login shell in a pseudo-terminal for each terminal the person opens.
It puts `mw` on the path with a credential that lasts at most as long as the terminal.

One stream carries output for all terminals on the opening page. Each message names its terminal.
The client chooses the emulator and draws the screen. Ghostty is the first choice for the client trial.
Mythwright ships no emulator.

## Reasons

A pseudo-terminal gives interactive programs a controlling terminal and lets them learn when the window changes size.
Sharing a stream leaves browser connections free for other requests. The daemon can check the opening page's
credentials on that stream and keep the shell alive through a brief interruption.

## Alternatives considered

- **One stream per shell.** A handful of terminals could use up the browser's connections to the daemon.
- **Draw a screen in the daemon.** That would tie every client to one interpretation of terminal output.

## Consequences

Clients separate output by terminal id and handle replay on reconnect. Only the same session and page key
can resume the stream. Another session of the same person can list and close terminals with `mw`.
A daemon restart ends the shells and invalidates their credentials.

## Where it lives

- `crates/hosting/src/terminal/unix.rs` starts the shell and `crates/people/src/terminal.rs` issues its credential.
- `crates/api/src/routes/terminals.rs` owns the stream and [security](../working/security.md#personal-terminals) describes its checks.
