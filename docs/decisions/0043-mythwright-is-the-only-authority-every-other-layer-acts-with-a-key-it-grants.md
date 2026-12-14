# 0043: Mythwright is the only authority; every other layer acts with a key it grants

## Status

accepted

## Date

2026-12-13

## Context

Mythwright is now one layer among several (decision 0041). A drawing kit, compute engines, applications built on
the runtime and a client rebuilt on the kit sit beside it, each in a repository of its own. Hosted services, sold
apart, will speak to factories too.

Security across those layers was being fixed as it was noticed, one repository at a time. On 2026-12-13 an
application on the runtime was found calling the factory with the person's own saved session. Every call it made
could do everything the person could, and the record could not tell its acts from theirs.

The owner was offered three things together: one authority, a security section in each repository's guide for
agents, and a security review before each release. Their word, 2026-12-13: "hmm i think I agree".

A review of this entry the same day, before it was merged, sharpened it. It keeps deciding who may do what apart
from proving who is calling. It names the grant an embedded component acts through, and asks a credential of every
local server. It isolates foreign codecs for good, and makes the release checklist a diff read mechanically.

## Decision

- **Mythwright is the only authority.** It alone decides who may do what to which resource: its accounts, groups,
  scopes, membership, grants and keys (`docs/working/security.md`). No other layer keeps rules of its own about that.
- **Authorising is apart from authenticating.** A local host, such as an app's panel server or the compute layer's
  native helper, proves who is calling with a secret made for its own process. It holds no rule of who may do what.
- **Every other layer acts with a key Mythwright grants, or holds nothing.** What each kind of layer may hold:
  - **A drawing kit, or a compute layer: nothing.** It knows no factory, holds no credential, and is handed only the
    data it draws or computes.
  - **An app on the runtime: one key**, with only the scopes it needs, granted once by a person and revocable by
    them. It is named in the record, so every event it causes says which app it was. Never the person's session.
  - **A client served from the factory's own origin: the person's session**, held as today's client holds it, with
    the key its page keeps (*HTTP and the client* in security.md).
  - **An embedded component: nothing.** It runs in a frame of no origin and asks its host by messages. The host acts
    for it with a grant held by the host alone (below).
- **An embedded component acts through a grant its host holds.** The host asks Mythwright for a grant narrowed from
  the session: this person, this component, narrow scopes, one project or resource.
  - It is held by the host and never passed into the frame. Each act is recorded as "person, through component X".
  - It is made for each load of the frame, and lasts 10 to 15 minutes. The host renews it only while the frame is
    mounted and the session is valid.
  - The host revokes it, as best it can, when the frame is unmounted and on `pagehide` (with `keepalive`). Signing
    out, the session running out and a scope dropped revoke it in cascade.
  - It is bound to its session, capped in number per session, and never inherits elevated scopes.
  - The host's dispatcher checks `event.source`, refuses a verb it does not know, and checks every resource named
    against the grant. The route that makes one is card mythwright-1393.
- **A local server asks a credential, even on 127.0.0.1.** Checks of `Host` and `Origin` stop browsers, never other
  programs of the machine. A panel with no credential lends the app's key to any of them.
  - An app's panel signs its page in as `mw open` does: a link that works once, an `HttpOnly` cookie, and a page key
    on every request.
  - A native helper listens on a Unix socket only the person may open (mode 0600), or on Windows a named pipe whose
    access list names only its owner.
  - Each desktop app has a web view profile and cookie store of its own (card mythwright-1392).
- **A desktop window's messages are for its own chrome alone.** A page may ask the window through its IPC to drag,
  resize, minimise, maximise or close it (`desktop::Ask`). It never reads or writes files, runs a program or makes a
  token, ever.
- **Untrusted files are read behind isolation, limits and an allowlist.**
  - A codec written in C, or reached through a foreign interface, is isolated for good, not only until it is fuzzed.
    It is compiled to WebAssembly and run under wasmtime, capped by default in memory, fuel and time.
  - The system's own media codecs and hardware decoding cannot become WebAssembly. They run only in a helper process
    the system sandboxes: seccomp and rlimits on Linux, a Job Object or AppContainer on Windows, Seatbelt on macOS.
    Its input is handed over as file descriptors.
  - What a file decodes to is limited before anything is allocated: pixels, layers, frames, tiles, decompressed
    bytes, the complexity of a colour profile, and time on the processor.
  - Only formats on an allowlist are read, each known by its magic bytes, never by its extension or media type,
    and none is guessed at. SVG and metadata are stripped of anything active: scripts, external entities, addresses.
  - What WebAssembly costs in speed is measured for each codec.
- **Each repository says so in its guide for agents.** A *Security* section in its `AGENTS.md` says what it exposes,
  what it may hold under this entry, and the gate or check that guards it.
- **Each release is reviewed for security** against the checklist in security.md, *Across the layers*, before its
  version is tagged. The checklist is read from the diff since the last release, item by item.

## Reasons

- One place that decides is one place to audit, revoke and observe (philosophy 0002). Authority copied into several
  layers drifts apart, and its gaps are found by accident, as decision 0027 found for programs the factory starts.
- A key granted to an app holds less than the person, is taken back without signing the person out, and names
  itself in every event. A session read from a file is all of the person, and unseen.
- Permissions are kept as granular as possible (the owner, 2026-12-04). A layer that holds nothing cannot leak it,
  and the kit and the engines are used by people who never run a factory.
- A frame holds code an agent may have written. A grant the frame never sees cannot be stolen by it, and a short life
  tied to the frame and the session bounds what a host's mistake could lend.
- A server on loopback that holds a key and asks no credential is a confused deputy. Every other program on the
  machine can make it act with that key, whatever a browser is kept from doing.
- Fuzzing finds what it finds and no more. A codec in a memory-unsafe language keeps its walls for good, so a fault
  nobody found yet reaches nothing.
- A checklist read as prose is passed by a tired reader. One driven by the diff names each new surface, so none is
  missed.

## Alternatives considered

- **Each layer keeps its own rules, fixed as gaps are found.** Lost: it is how an app came to hold the person's
  whole session, and nothing said what any layer was allowed to hold.
- **An app uses the person's session, since it runs on their machine for them.** Lost: it gives the app everything,
  revoking it signs the person out, and the record shows the app's acts as the person's own.
- **A second authority in an app or the hosted services, kept in step with Mythwright's.** Lost: two places that
  decide must agree for ever, and a free installation reaches no hosted service. A service that vouches for people
  does so as an issuer the owner names (decision 0038), and Mythwright still decides what they may do.
- **A grant handed into the frame, for it to call the factory itself.** Lost: the frame holds code nobody reviewed,
  and anything it holds it can send anywhere it can reach.
- **`Host` and `Origin` checks alone for a server on loopback.** Lost: they stop a browser's page, not a program of
  the machine, which sends whatever headers it likes.
- **A foreign codec isolated only until it is fuzzed.** Lost: a fuzzed codec still has faults nobody found, and the
  walls cost little beside what one would let through.
- **A security review only when something is found.** Lost for the same reason as the first.
- **A checklist of principles, read as prose.** Lost: it says what to care about but not where to look, and a new
  route or verb slips past it.

## Consequences

- An app that reads the person's session today moves to a key of its own. Until it does, it is a known gap, queued
  in its repository and named in its *Security* section.
- Today a person makes an app's key by hand (`mw key <name> --scope ...`) and hands it over as a file. An app asking
  for one, with the person approving each scope it asks, is still to be specified as a card.
- A kit or an engine never reaches the factory itself. What needs the factory goes through the app or client using
  it, with that app's key or that client's session.
- An embedded component that needs the factory waits for the route that makes a grant (card mythwright-1393). Until
  then it is handed data alone.
- An app's panel server with no credential of its own is a known gap, named in *Across the layers* until it signs
  its page in as `mw open` does.
- Each foreign codec runs slower as WebAssembly. That cost is measured per codec and weighed, never a reason to run
  one unwalled.
- Every release costs the checklist's reading. An item found holds the release until it is fixed, or written down as
  a known gap with where it is queued.

## Where it lives

- `docs/working/security.md`, *Across the layers*: what each kind of layer is exposed to, untrusted files, local
  servers and helpers, desktop windows, embedded components, the release checklist and the known gaps.
- What a key is today: `people::keys`, `kernel::principal`, `Principal::key`, and `source.actor` naming `key:<id>`.
- The client's policy (`served::client::CLIENT_POLICY`), the request guard (`served::guard`), and the frame protocol
  in `docs/working/visuals.md`.
- How `mw open` signs a browser in: *Sign-in and sessions* in security.md, `opened::Links`.
- The desktop window's IPC: `desktop::Ask`, read in `desktop/src/main.rs`, and `desktop::open_outside`.
- Each other repository's `AGENTS.md`, *Security*.
