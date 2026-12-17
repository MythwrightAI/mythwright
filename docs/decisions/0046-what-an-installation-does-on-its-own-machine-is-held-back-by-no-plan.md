# 0046: What an installation does on its own machine is held back by no plan

## Status

accepted

## Date

2026-12-15

## Context

An installation kept a plan: free, premium or enterprise, set by its owner in System or with `mw tier`. It decided one
thing. On free, inviting people was refused, and so was naming an issuer that brings people in. Nothing checked
what was set: whoever managed the factory chose any of the three, and paid nobody.

The owner, 2026-12-15, had the Plan section taken out of System (card 1530), and was then asked whether the one-person
limit should go with it: yes (card 1535).

## Decision

- **What an installation can do on its own machine is never held back by a plan.** Inviting people, and letting an
  issuer bring them in, take the right to do so and nothing else.
- **What is paid for is what we run for people**: reaching each other through our servers, hosting, publishing. Those
  services check it at their own door. The application neither keeps nor reads a plan.
- **Who may invite is as it was**: the permission (`admin`), a person's grant, and elevation where naming an issuer
  asks for it.

This changes one line of decision 0038, which said that naming an issuer takes the premium or enterprise tier. The
rest of 0038 holds.

## Reasons

- The limit held nobody back who looked for the switch, and stood in the way of everybody who did not.
- The program is open source. A check it makes of itself is one anybody may take out, and is not what a service can be
  sold by.
- With it gone, nothing here asks or keeps what a person pays, which is one thing less to say of them.

## Alternatives considered

- **Keep the plan and hide it.** Lost: a refusal that names something nobody can find.
- **Keep it for the hosted service to set.** Lost: the service can refuse at its own door, with no word kept here.

## Consequences

- The value goes from the account, with its route (`POST /api/tier`), its event (`identity.tier`) and `mw tier`. An
  account and `GET /api/me` say no plan. `can_invite` says whether who asks manages the factory.
- The column `tier` of `accounts` stays, since table steps only grow at the end. It is written `free` and read by
  nothing. A factory from before opens as it was, and loses nobody.
- A check that a person without the right is refused holds on a factory that was on free.

## Where it lives

`crates/people` (`invited`, `issuers`, `outside`, `identity`), `crates/api/src/routes/mod.rs` (`/api/me`),
`ui/src/views/invite.tsx` and `participants.tsx`; the API suite's `access.rs`
(`bringing_people_in_takes_the_right_to_and_no_plan`).
