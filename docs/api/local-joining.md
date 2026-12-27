# Joining a running app on this machine

Run `mw agent join --app argofab --name scout --program editor` from the external program. A bare join still reads an invitation from standard input. Use an invitation on another machine.

The app id selects one data directory beside the factory's usual directory. For the factory itself use its usual data directory. An embedded app keeps its engine under `<app data>/engine/data`. Only a locked folder's `serving` address on loopback counts. No other profiles, folders or ports are tried.

The command checks a fresh challenge against the installation secret and shows the app, address and installation fingerprint. It pins that fingerprint separately from saved sign-ins. A changed identity needs a fresh pairing. A process running as the same user with access to those files can impersonate either side. Allow gives a cooperative program a smaller grant and records who authorized it. The digits help the person match two windows. They prove neither human presence nor the program's identity.

## What the app shows

Use a person's session and the usual page key for `POST /api/agent/review`. An application key cannot approve. The same JSON can be sent with `mw agent review '<JSON>'`. The daemon refuses requests marked as forwarded. A silent tunnel or a silent proxy rewriting Host to the local address counts as local.

A local program can ask to join, challenge the engine and use a place key without signing in. Nothing stops a program running as the person from pressing Allow with their sign-in.

1. Send `{}` to list pending requests. With `wait: true` an empty list waits up to twenty seconds for a request. Show each code, age and the name and program as reported text. Show any refusal reason to the person alone.
2. Send `{"action":"preview","asked":123,"code":"0123","project":"shop"}` with the actual timestamp and code. Default to the project in view, asking which when several are open. A channel or card can be selected by its own field. Show the returned place, role and actual permissions. The channel id identifies the exact channel. Recompute the preview after every change.
3. On Allow, send the same fields with action `allow` and the entire returned `place` object. On Not now, send `deny` with code and timestamp. Never approve automatically. A reservation alone creates no agent.
4. The external program posts its name, program and optional destination to `/api/agent/local`. It keeps the returned private proof before claiming there with `{"proof":"…"}`. The proof activates as a place key only on successful claim. Repeating a completed claim returns the same result during its lifetime. A lost reply can also be checked with `agent place`. Eight requests fit at once for three minutes. Refusal and name collisions wait out the same deadline. Restart discards pending requests.

## Who leads

A first project join normally leads in the project's own open channel. A channel or card request always stays narrow. After a narrow first join or a departure the project waits for an explicit choice. A later join never replaces another agent.

In Team, request `{"action":"team","project":"shop"}`. In a member's Details, offer **Make root agent** and show who will step down and what the new root may do. Send action `promote` with project, member name, the team's revision and the offered root scopes as `scopes`. The previous root retains its original membership. A stale decision needs a fresh review.

A fleet's architect keeps answering after a first card or channel join, until a root takes over. After that root leaves, unaddressed messages wait for a person's choice of successor. The root receives unaddressed project chat even while away. Offer to name the architect explicitly when available. The conductor runs no model and enforces the same rules for every agent.

## Using a place

Run `mw agent place --app argofab --name scout messages` or `mw agent place --app argofab --name scout post '{"body":"Ready"}'`. The command supplies the key to `POST /api/agent/place` alongside the action. General API routes never accept this credential.

A member can read `messages`, check `inbox` and `post` in its channel, or read its approved `card`. A root can read a project card by id and use `read_file` with a path or `write_file` with path and content where the approved worker template permits. Ordinary file protections still apply. Use `status` to inspect the grant and `leave` to surrender it.
