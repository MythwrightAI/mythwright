# Product vision

**Build your most ambitious software with confidence.** Run agents as a
team on your own machine, arranged the way you choose. A/B anything about
how they work (a model, a prompt, a whole way of doing a card) on your
real backlog, and read the counts side by side. Canary what they ship.

Here is where Mythwright is headed, and what will not change. Detailed
plans, and what is still being designed, are in [roadmap.md](roadmap.md).

**Paid services, and a product that stays free to run yourself.** Working
as a team across machines, and publishing to the web, will be paid,
hosted services. They are the cloud parts, and a convenience: most of what
makes it better for a team can be run on your own. Everything in this
repository stays free to run yourself:

- A free installation never contacts our services. The `offline` gate
  runs the whole product with the network cut off, and fails on a single
  packet sent outside.
- Nothing in the application depends on our services.
- Two machines of yours can be linked directly: one is the hub, and the
  other joins it with an invitation. What passes between them is encrypted ([architecture.md](architecture.md), *More
  than one device*). The application's side of every link is here, so
  what carries the traffic can be yours. The relay we host, for machines
  that cannot reach each other, is not open source.

**Working with git inside Mythwright is a high priority.** Most of what
people use a code hosting service for should be done well here, beside the
agents: reading a change and its diffs, reviewing and merging it, its
checks and pipelines, and its board. The hosting service stays where code
is shared; Mythwright is where the work on it happens.

**More done locally.** That includes standing up the infrastructure a
change needs on your own hardware to test it. It also includes research
(one architecture against another, one thread against many) before anything
reaches a cloud.

**Settings, and blueprints in JavaScript.** Settings are rows, mirrored by
TOML files anyone can diff. Blueprints are Rust for the core everyone uses
and JavaScript for the rest, loaded live, held in a sandbox, and raced
against what ships before they are trusted. Blueprints were once a
language of our own; [archive/readme-history.md](archive/readme-history.md)
says why that changed.

**Agents kept within their bounds, as safely as we can make it.** You
should be able to let agents work without watching them. Each agent holds
only the permissions it was given, and never widens them itself. Its
program works behind a wall, and anything more it asks for waits for a
person. Everything it does is recorded and credited to it.

**A person at review is the default, and you can change it.** It ships
with people reviewing cards and approving what waits for a go-ahead.
A line with no person in it can be built from what exists: a council of
agents for review (a row of `segments`), a passing review that merges,
and a pipeline that deploys when a branch moves.

Two things stay with a person by design. An agent never widens what it
may do, or changes its own settings. And the go-ahead a run waits for
(`approval.ask`) is given by a person.

**Bring your own agent.** If the agent you use has no package yet, have
your agent write one from [own-agent.md](own-agent.md). A
package can live anywhere (a `local/` folder of the checkout is ignored by
git), and `mw package add <folder>` checks it and copies it in.

**Extensions and connectors** will come from us and from other people. A
package runs its program as you, so install only packages you trust.

**Coming later:**

- Sharing blueprints and settings with other people.
- The blueprints that ship as JavaScript, versioned and released apart
  from the program, always free. They will install and update like an
  extension, with no restart, and a version you have will keep working.
- The interface in more languages.

**What to expect.** This is a preview made by a small team. Issues are
read, but there are no promised response times or release dates.
