// The dialog that adds an agent, the one dialog for it wherever it is
// opened: beside a channel (`participants.tsx`), where the agent is
// brought into that channel and may be one there is already; and on the
// Agents tab (`agentlist.tsx`), where it is a new one and is put in no
// channel. Both ask first, by the same cards, whether it is one this
// factory runs or one from outside (`WayChoice`), each offered on the
// page only to whoever the daemon would let (`waysOffered`).
//
// Both ask the same: its name, what it runs on and its model, what it
// may do unasked and what it is told. Beside a channel it is asked first,
// where whoever adds may take both ways (`waysOffered`, as on the page),
// whether the agent is one this factory runs or one from outside, a
// program somebody runs for themselves: that one is invited with what the
// Agents tab's dialog asks (`external.tsx`, its parts and not a copy),
// brought into the channel at once, where it is listed as invited until
// it joins, and its invitation is shown once. A name an agent has is
// that agent, of either kind, brought in with nothing else asked: one
// this factory runs as a member is, by somebody who may not apply its
// text (`broughtBy`). From the page it is also asked
// which project it works in, of the workspace the side panel is of, and
// where that project has environments which one it works under, since
// the daemon refuses one there that says none (`Agents::none_said`).
// What the page has decided is `agentadded.ts`. The new agent is listed
// by what the daemon says of it (`agent.slot.created`), which the store
// follows, so the page reads nothing again for it; what the daemon
// refuses is said in its sentence, with the dialog staying.

import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import { api, call } from '../api.ts';
import type { Model, Provider, Slot } from '../api.ts';
import { addClosed, addedBody, addedSaid, asksOf, beginsOn, broughtBy, comingOf, doneBy, invitedInto, invitesOn, takenBy, thereSaid, waysOffered } from '../agentadded.ts';
import type { Way } from '../agentadded.ts';
import { held } from '../chosen.ts';
import { namesOf } from '../envsheld.ts';
import { nameOf } from '../external.ts';
import { MORE, TYPED, choices, offered, seeMore, shortened } from '../models.ts';
import { shown } from '../narrowed.ts';
import { workspaces } from '../spaces.ts';
import { hashed } from '../kept.ts';
import { sameScopes, sectionKey, settingsOf } from '../membersettings.ts';
import type { Of } from '../membersettings.ts';
import { AboutMark } from './aboutmark.tsx';
import { adapters, agents, channels, me, meta, permissionModes, projects, providers, refreshAgents, showSide, toast } from '../store.ts';
import { Modal } from '../ui.tsx';
import { beginsWith, holdsSaid, offeredOf, projectFrom, readTemplates, standingOf, vouchFor } from '../templates.ts';
import type { Template } from '../templates.ts';
import { listed } from '../workspaces.ts';
import { AgentPick } from './agentpick.tsx';
import { CalledSaid, InviteFields, InviteForm, Invitation, OUTSIDE_SAID, firstAsking, invite } from './external.tsx';
import { FillHead, Kept, PickLines } from './picklines.tsx';
import { GroupsPick } from './heldby.tsx';
import type { Pickable } from './picklines.tsx';
import { signs } from './signs.tsx';
import { classes } from '../util.ts';
import { MemberSettings, useSet } from './membersettings.tsx';
import type { Asking, Invited } from './external.tsx';

/** The two an agent added beside a channel may be, chosen at the dialog's head: each in a few words, and in a sentence under the choice once it is chosen. */
const WAYS: [Way, string, string, string][] = [
  [
    'runs',
    'Run by this factory',
    'On a model of your choosing, started here.',
    'An agent works from a slot: a place with its own credential, tools and permissions. Name one that exists to add it here, or a new one to create it.',
  ],
  [
    'outside',
    'From outside',
    'Somebody runs it themselves, and it joins with an invitation.',
    'An agent from outside is a program somebody runs for themselves, here or on another machine, under a name of its own. This factory starts nothing for it and gives it no work: it reads what is said where it is, and takes its cards up itself. Name one that is here already to add it, or a new one to invite it.',
  ],
];

/** What is said under the choice on the Agents tab, where the agent is a new one and is put in no channel. */
const PAGE_SAID: Record<Way, string> = {
  runs: 'An agent works from a slot: a place with its own credential, tools and permissions. This makes a new one, in no channel: it is brought into one from the channel’s members.',
  outside: OUTSIDE_SAID,
};

/** Each way as a line of the first step (`picklines.tsx`): its mark, title and a line under it, as the channel's dialog lists them. */
export const WAY_LINES: Record<Way, Pickable<Way>> = {
  runs: { key: 'runs', mark: signs.robot(), title: 'An agent run here', says: 'One this factory runs, on a model of your choosing.' },
  outside: { key: 'outside', mark: signs.globe(), title: 'An agent from outside', says: 'Somebody runs it themselves, and it joins with an invitation.' },
};

/**
 * The Agents tab's one dialog for an agent, picked then filled (card 829): which it is first, a line each, where both
 * ways are offered (`waysOffered`); then added, where this factory runs it (`AddAgent` with no channel), or invited,
 * where it is from outside (`InviteForm`), with its invitation shown once. With one way its form is shown at once.
 */
export function AddOrInviteAgent({ onClose }: { onClose: () => void }) {
  const ways = waysOffered(me.value?.principal.scopes ?? []);
  const [way, setWay] = useState<Way | null>(ways.length === 1 ? ways[0]! : null);
  const [seen, setSeen] = useState<Way[]>(() => (way ? [way] : []));
  const [was, setWas] = useState<Way | null>(null);
  const [made, setMade] = useState<Invited | null>(null);
  if (made) return <Invitation made={made} onClose={onClose} />;
  const pick = (one: Way) => {
    setSeen((had) => (had.includes(one) ? had : [...had, one]));
    setWay(one);
  };
  return (
    <Modal onClose={onClose} class={classes('add-or-invite', way && 'filling')}>
      <div class="stack add-or-invite-agent" data-way={way ?? undefined}>
        {way === null ? (
          <>
            <h2>Add or invite an agent</h2>
            <PickLines lines={ways.map((one) => WAY_LINES[one])} label="Which agent it is" onPick={pick} first={was} />
          </>
        ) : (
          <>
            <FillHead
              title={WAY_LINES[way].title}
              onBack={
                ways.length > 1
                  ? () => {
                      setWas(way);
                      setWay(null);
                    }
                  : undefined
              }
            />
            <p class="muted add-agent-said">{PAGE_SAID[way]}</p>
          </>
        )}
        <Kept seen={seen} at={way} form={(one) => (one === 'runs' ? <AddAgent onClose={onClose} /> : <InviteForm onMade={setMade} onClose={onClose} focus />)} />
      </div>
    </Modal>
  );
}

/** One invited beside a channel, with what became of bringing it in: shown once, by whoever opened the dialog. */
export interface InvitedHere {
  invited: Invited;
  refused: string | null;
}

/**
 * Adds an agent: to `channel`, giving it a slot if it has none; or, with
 * no channel, a new one that works in a project of the workspace showing
 * or in none, and is in no channel. Beside a channel it is the agent's
 * part of the dialog that adds to a channel (`addmember.tsx`), which has
 * the dialog, its heading and the choice of who it is: this is what is
 * under those, and an invitation it makes is handed to it to show
 * (`onInvited`). `focus` is whether the caret begins in its name, which it
 * does only where the dialog began on it.
 */
export function AddAgent({ channel, way: asked, onClose, focus = true, onInvited }: { channel?: string; way?: Way; onClose: () => void; focus?: boolean; onInvited?: (made: InvitedHere) => void }) {
  const page = channel === undefined;
  const known = agents.value.filter((slot) => slot.active);
  // Beside a channel, each way is offered only to whoever the daemon would let take it (`waysOffered`), as on the page.
  const mine = me.value?.principal.scopes ?? [];
  const ways = page ? (['runs'] as Way[]) : waysOffered(mine);
  const applies = ways.includes('runs');
  // Beside a channel it is of the way the line picked says (card 829), which does not change while it is shown.
  const way: Way = page ? 'runs' : (asked ?? ways[0] ?? 'runs');
  // The name a first agent is offered is one the factory runs: it is not offered to one from outside.
  const [name, setName] = useState(known.length === 0 && way === 'runs' ? 'builder' : '');
  const [program, setProgram] = useState<Program>({ adapter: adapters.value.fallback, model: '', mode: '', instructions: '' });
  const { adapter, model, instructions } = program;
  const mode = modeOf(adapter, program.mode);
  const input = useRef<HTMLInputElement>(null);
  useLayoutEffect(() => {
    if (focus) input.current?.focus();
  }, []);
  // Beside a channel: which it is, what that comes to with the name typed, and what an invitation is made with.
  const coming = comingOf(way, name, known);
  const existing = !page && coming.kind === 'there' ? known.find((slot) => slot.name === coming.slot.name) : undefined;
  const asks = page ? { program: true, invitation: false } : asksOf(coming);
  const here = channels.value.find((one) => one.id === channel);
  const [asking, setAsking] = useState<Asking>(() => firstAsking(invitesOn(here?.project, projects.value)));
  // What may be set of it beside a channel: what it may ask of the factory, by area, sent with the add or the invitation.
  const outsideNow = coming.kind === 'invited' || (coming.kind === 'nothing' && coming.way === 'outside');
  // Where a new agent starts (card 870): a template, read once as the dialog opens, or none, which holds nothing.
  const [templates, setTemplates] = useState<Template[] | null>(null);
  const [from, setFrom] = useState('');
  const chosen = offeredOf(templates ?? []).find((one) => one.name === from) ?? null;
  const usualOf = outsideNow ? (meta.value?.external_scopes ?? []) : (chosen?.holds ?? []);
  const of: Of = existing ? { kind: 'agent', coming: 'there', slot: existing } : { kind: 'agent', coming: outsideNow ? 'invited' : 'new', usual: usualOf, from };
  const sections = page ? [] : settingsOf(of, me.value?.principal.scopes ?? []);
  const holding = sections.find((section) => section.section === 'holds');
  const [scopes, setScopes] = useSet(sectionKey(of), holding?.section === 'holds' ? holding.scopes : []);
  const sends = holding?.section === 'holds' && holding.sent;

  // From the page: the projects of the workspace the panel is of, beginning on the one the page is narrowed to.
  const offeredProjects = listed(projects.value, workspaces.value, held.value);
  // None begins on no project; a template that asks, on the one the page is narrowed to (`projectFrom`).
  const [project, setProject] = useState('');
  const inView = beginsOn(shown.value, offeredProjects);
  const environments = page ? namesOf(project) : [];
  const [under, setUnder] = useState('');
  // Where one of no project works: where it is asked, as a new one does, unless its template says.
  const [works, setWorks] = useState('asked');
  const taken = page ? takenBy(name, agents.value) : null;
  const closed = page ? addClosed(taken?.name ?? null, environments, under) : null;
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  // The groups a new one is put in (card 1065): it holds what they hold, and nothing of its own unless more is chosen.
  const [groups, setGroups] = useState<string[]>([]);
  const called = (id: string) => projects.value.find((one) => one.id === id)?.name ?? id;
  // Chosen, a template fills the form, and nothing is added yet: what it holds, how much it may do, what it is told, and where it works.
  const startFrom = (name: string, all: Template[] = templates ?? []) => {
    const one = offeredOf(all).find((each) => each.name === name) ?? null;
    setFrom(one ? name : '');
    setProgram((now) => ({ ...now, mode: one?.permission ?? '', instructions: one?.told ?? '' }));
    setProject(projectFrom(one, inView));
    setUnder('');
    setWorks(one?.works ?? 'asked');
  };
  const read = () =>
    void readTemplates().then(
      (all) => {
        setTemplates(all);
        const begins = beginsWith(all);
        if (begins && !from) startFrom(begins, all);
      },
      () => setTemplates([]),
    );
  useEffect(read, []);
  // Whether it is a new agent this factory runs, which is where it starts from a template or none.
  const starts = page || coming.kind === 'new' || (coming.kind === 'nothing' && way === 'runs');

  const submit = async (event: Event) => {
    event.preventDefault();
    if (!page) {
      if (busy || coming.kind === 'nothing') return;
      setBusy(true);
      setError('');
      const into = here ? hashed(here) : `#${channel}`;
      try {
        if (coming.kind === 'invited') {
          const invited = await invite(nameOf(name), sends ? { ...asking, scopes } : asking);
          // Listed from now, as invited, among the channel's members too once it is brought in.
          void refreshAgents();
          // Invited, it is shown whatever becomes of bringing it in: it is not shown again.
          let refused: string | null = null;
          try {
            await api.addPerson(channel, `agent:${invited.agent.name}`);
          } catch (err) {
            refused = err instanceof Error ? err.message : String(err);
          }
          onInvited?.({ invited, refused });
          return;
        }
        // What was changed of one that is there is given it first, through its own route, as the Tools panel gives it.
        if (existing && sends && !sameScopes(scopes, existing.scopes)) await api.giveAgent(existing.name, scopes);
        if (existing && broughtBy(existing, applies) === 'member') await api.addPerson(channel, `agent:${existing.name}`);
        else
          await api.bringIn(
            channel,
            existing
              ? { name: existing.name }
              : {
                  name: name.trim(),
                  adapter,
                  model: model || undefined,
                  instructions: instructions || undefined,
                  permission_mode: mode || undefined,
                  scopes: sends ? scopes : undefined,
                  template: chosen?.name,
                  groups: groups.length ? groups : undefined,
                  // A template of no project makes one of none here too, where the channel would give it its project.
                  project: chosen?.project === 'none' ? '' : undefined,
                },
          );
        toast(`${existing?.name ?? nameOf(name)} is now in ${into}`);
        onClose();
      } catch (err) {
        setError(err instanceof Error ? err.message : String(err));
        setBusy(false);
      }
      return;
    }
    if (busy || closed) return;
    setBusy(true);
    setError('');
    try {
      const body: Record<string, string | string[]> = addedBody({ name, adapter, model, instructions, mode, project, environments, under });
      if (chosen) body.template = chosen.name;
      if (groups.length) body.groups = groups;
      if (!project) body.works = works;
      // A daemon from before says no environment of an agent.
      const slot = await call<Slot & { environment?: string }>('POST', '/agents', body);
      toast(addedSaid(slot.name, slot.project ? called(slot.project) : null, slot.environment || null));
      onClose();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
      setBusy(false);
    }
  };

  const form = (
    <form class={`stack add-agent${asks.invitation ? ' invite-agent' : ''}`} onSubmit={(event) => void submit(event)}>
      {page ? (
        <label>
          Name
          <input ref={input} required value={name} onInput={(event) => setName(event.currentTarget.value)} />
        </label>
      ) : (
        <AgentPick value={name} onInput={setName} here={new Set(here?.members.map((member) => member.actor) ?? [])} outside={way === 'outside'} field={input} />
      )}
      {!page && coming.kind === 'invited' && <CalledSaid typed={name} />}
      {/* What the way picked means, under the name: the line's title said what it is. */}
      {!page && <p class="muted add-agent-said">{WAYS.find(([one]) => one === way)![3]}</p>}
      {/* Its name first, as in every form; then where it starts, above what that fills. Drawn at once, with None alone
          until the templates are read, so that nothing under it moves as they come. */}
      {starts && <StartFrom templates={templates ?? []} value={from} onChange={(name) => startFrom(name)} onVouched={read} />}
      {page && (
        <WhereFields
          project={project}
          under={under}
          offered={offeredProjects}
          environments={environments}
          onProject={(one) => {
            setProject(one);
            setUnder('');
          }}
          onUnder={setUnder}
          works={works}
          onWorks={setWorks}
        />
      )}
      {starts && <GroupsPick chosen={groups} onChange={setGroups} who="agent" />}
      {existing && <p class="muted add-agent-there">{thereSaid(existing, Date.now())}</p>}
      {asks.invitation && <InviteFields asking={asking} onChange={setAsking} holds={false} />}
      {asks.program && <ProgramFields value={program} onChange={setProgram} onClose={onClose} paired fresh />}
      {/* What it may do in the channel, folded until opened (card 829). */}
      {!page && sections.length > 0 && (
        <details class="add-folded add-agent-may">
          <summary>What it may do in the channel</summary>
          <MemberSettings sections={sections} scopes={scopes} onScopes={setScopes} />
        </details>
      )}
      {error && <p class="error-text">{error}</p>}
      {closed && !error && <p class="faint add-agent-closed">{closed}</p>}
      <div class="row modal-foot">
        <button type="button" onClick={onClose}>
          Cancel
        </button>
        <button class="primary" type="submit" disabled={page ? busy || !!closed || !name.trim() : busy || (asks.invitation && coming.kind !== 'invited')}>
          {page ? 'Add agent' : doneBy(coming)}
        </button>
      </div>
    </form>
  );
  // On the page it is drawn inside the dialog that adds or invites one, which has its heading and what is said of it.
  return form;
}

/**
 * Where a new agent starts (card 870): None, which holds nothing, then each template offered, with what it is for and
 * how it stands. One changed since it was vouched for is listed and cannot be chosen until somebody holding all it
 * gives reads it and uses it (`Use this template…`, which vouches for it as they are).
 */
function StartFrom({ templates, value, onChange, onVouched }: { templates: Template[]; value: string; onChange: (name: string) => void; onVouched: () => void }) {
  const offered = offeredOf(templates);
  const chosen = offered.find((one) => one.name === value) ?? null;
  const unvouched = offered.filter((one) => !one.vouched);
  const [error, setError] = useState('');
  return (
    <div class="stack start-from">
      <label>
        Start from
        <select aria-label="The template it starts from" value={value} onChange={(event) => onChange(event.currentTarget.value)}>
          <option value="">None</option>
          {offered.map((one) => (
            <option key={one.name} value={one.name} disabled={!one.vouched}>
              {one.title}
              {standingOf(one) ? ` (${standingOf(one)})` : ''}
            </option>
          ))}
        </select>
      </label>
      <p class="muted start-from-said">
        {chosen?.says ? `${chosen.says} ` : ''}
        {holdsSaid(chosen)}
      </p>
      {unvouched.map((one) => (
        <details key={one.name} class="add-folded use-template">
          <summary>Use {one.title}…</summary>
          <p class="muted">It changed since it was vouched for. Read what it says; using it vouches for it as you, which takes holding all it gives.</p>
          <pre class="use-template-text">{one.text ?? ''}</pre>
          {error && <p class="error-text">{error}</p>}
          <button
            type="button"
            onClick={() =>
              void vouchFor(one.name).then(
                () => {
                  setError('');
                  onVouched();
                },
                (err: unknown) => setError(err instanceof Error ? err.message : String(err)),
              )
            }
          >
            Use this template
          </button>
        </details>
      ))}
    </div>
  );
}

/** What runs an agent and what it is told: its program, its model, how much it may do unasked and its standing instructions. `mode` is empty for the usual one. */
export interface Program {
  adapter: string;
  model: string;
  mode: string;
  instructions: string;
}

/**
 * The approval mode an agent on `adapter` is given, as the factory's word its program's mode stands for: `asked` where
 * its program has it; else the nearest its program has that lets it do no more (from `edit`, `read`); else its program's
 * default; else the first. Changing what runs an agent keeps the nearest, as its model is kept.
 */
export function modeOf(adapter: string, asked: string): string {
  const modes = modesOf(adapter);
  if (modes.some((one) => one.name === asked)) return asked;
  const order = ['read', 'edit', 'full'];
  const less = order.slice(0, Math.max(0, order.indexOf(asked))).reverse().find((word) => modes.some((one) => one.name === word));
  return less ?? (modes.find((one) => one.usual) ?? modes.find((one) => one.name === 'edit') ?? modes[0])?.name ?? '';
}

/** One approval mode an agent's program offers: the factory's word it is kept as (`name`), and what its program calls it and says of it. */
export interface Offered {
  name: string;
  called: string;
  means: string;
  usual: boolean;
}

/** The approval modes of the program `adapter` runs (card 918): its own, in its words, or the factory's where its package says none. */
export const modesOf = (adapter: string): Offered[] => {
  const chosen = providers.value.find((provider) => provider.name === adapter);
  if (chosen?.modes?.length) return chosen.modes.map((mode) => ({ name: mode.is, called: mode.name, means: mode.says, usual: mode.default }));
  return permissionModes.value.filter((mode) => chosen?.permissions?.includes(mode.name) ?? true).map((mode) => ({ name: mode.name, called: mode.name, means: mode.means, usual: mode.name === 'edit' }));
};

/** What its program's mode is called where a person reads it: its own word, and the factory's beside it where they differ. */
export const modeSaid = (mode: Offered): string => (mode.called === mode.name ? mode.called : `${mode.called} (${mode.name})`);

/** What the ? beside an agent's approval mode says: which enforces what, of the three things that hold an agent. */
export const modeAbout = (program: string): string =>
  `How much ${program} does without asking: its own approval mode, which ${program} enforces, not the factory, and which differs from one program to another. Run for a piece of work, nobody can answer it, so whatever it would ask about is refused. It is not what the agent holds (what it may ask of the factory, which the daemon enforces), nor its wall (what of this device it is shown, which the system enforces).`;

/**
 * The fields of what runs an agent, as the dialog that adds one asks them
 * and an agent's setup in the drawer changes them (`agentedit.tsx`).
 * `closed` says why none of it may be changed, and `fullClosed` why it may
 * not be let do anything unasked. `fresh` is where no model is chosen yet
 * (`ModelPicker`).
 */
export function ProgramFields({ value, onChange, onClose, closed, fullClosed, paired = false, fresh }: { value: Program; onChange: (next: Program) => void; onClose?: () => void; closed?: string | null; fullClosed?: string | null; paired?: boolean; fresh?: boolean }) {
  const { adapter, model, instructions } = value;
  const chosen = providers.value.find((provider) => provider.name === adapter);
  const modes = modesOf(adapter);
  const mode = modeOf(adapter, value.mode);
  const shut = !!closed;
  // A model belongs to what offers it; another provider starts from its own default.
  // Its approval mode is kept, or the nearest the other program has (`modeOf`).
  const pick = (name: string) => onChange({ ...value, adapter: name, model: '', mode: modeOf(name, modeOf(adapter, value.mode)) });
  const runs = (
    <>
      <label>
        Runs on
        <select value={adapter} disabled={shut} title={closed ?? undefined} onChange={(event) => pick(event.currentTarget.value)}>
          {providers.value.map((option) => (
            <option key={option.name} value={option.name}>
              {option.title}
              {option.kind === 'builtin' ? ' (offline, no model needed)' : ''}
              {option.available ? '' : ' (its program is not installed here)'}
            </option>
          ))}
        </select>
      </label>
      {chosen?.kind === 'builtin' && providers.value.length === 1 && (
        <p class="muted">
          Real agents come as packages, and none is installed yet.{' '}
          <button
            type="button"
            class="ghost link"
            onClick={() => {
              onClose?.();
              showSide('extensions', false);
            }}
          >
            Install one from Extensions
          </button>
        </p>
      )}
      {chosen && chosen.kind !== 'builtin' && <ModelPicker provider={chosen} value={model} onChange={(next) => onChange({ ...value, model: next })} closed={closed} fresh={fresh} />}
      {chosen && chosen.kind !== 'builtin' && modes.length > 0 && (
        <label class="program-mode">
          <span class="program-mode-head">
            Approval mode, set by {chosen.title}
            <AboutMark about={modeAbout(chosen.title)} />
          </span>
          <select value={mode} disabled={shut} title={closed ?? undefined} onChange={(event) => onChange({ ...value, mode: event.currentTarget.value })}>
            {modes.map((one) => (
              <option key={one.name} value={one.name} disabled={one.name === 'full' && !!fullClosed && mode !== 'full'} title={one.name === 'full' ? (fullClosed ?? undefined) : undefined}>
                {one.called}: {one.means}
              </option>
            ))}
          </select>
          {modes.length < permissionModes.value.length && (
            <span class="muted">{chosen.title} has no mode that does less: run for one request, its program asks nobody's leave.</span>
          )}
        </label>
      )}
    </>
  );
  const told = (
    <label>
      Standing instructions (optional)
      <textarea value={instructions} disabled={shut} title={closed ?? undefined} onInput={(event) => onChange({ ...value, instructions: event.currentTarget.value })} />
    </label>
  );
  // In the dialog that adds one (card 829): what runs it two to a row, and its standing instructions folded until opened.
  if (paired)
    return (
      <>
        <div class="program-pair">{runs}</div>
        <details class="add-folded add-agent-told">
          <summary>Standing instructions</summary>
          {told}
        </details>
      </>
    );
  return (
    <>
      {runs}
      {told}
    </>
  );
}

/** Which project an agent works in, of `offered`, and where that project has environments which one it works under. */
export function WhereFields(props: {
  project: string;
  under: string;
  offered: readonly { id: string; name: string }[];
  environments: readonly string[];
  onProject: (project: string) => void;
  onUnder: (under: string) => void;
  closed?: string | null;
  /** Where it works being of no project, asked of one of no project where it may be said. */
  works?: string;
  onWorks?: (works: string) => void;
}) {
  const shut = !!props.closed;
  return (
    <>
      <label>
        Project
        <select aria-label="The project it works in" value={props.project} disabled={shut} title={props.closed ?? undefined} onChange={(event) => props.onProject(event.currentTarget.value)}>
          <option value="">No project</option>
          {props.offered.map((one) => (
            <option key={one.id} value={one.id}>
              {one.name}
            </option>
          ))}
        </select>
      </label>
      {props.environments.length > 0 && (
        <label>
          Environment
          {/* Nothing is chosen until somebody chooses: an agent of this project works under one of them. */}
          <select aria-label="The environment it works under" value={props.under} disabled={shut} title={props.closed ?? undefined} onChange={(event) => props.onUnder(event.currentTarget.value)}>
            <option value="" disabled>
              Choose an environment
            </option>
            {props.environments.map((one) => (
              <option key={one} value={one}>
                {one}
              </option>
            ))}
          </select>
          <span class="muted">What its program is handed of the environment: what is marked there for agents.</span>
        </label>
      )}
      {props.project === '' && props.onWorks && (
        <label>
          Works in
          <select aria-label="Where it works, being of no project" value={props.works ?? 'asked'} disabled={shut} title={props.closed ?? undefined} onChange={(event) => props.onWorks!(event.currentTarget.value)}>
            <option value="asked">Where it is asked: the project of what each piece of work is about</option>
            <option value="own">Its own folder, whatever it is asked about</option>
          </select>
        </label>
      )}
    </>
  );
}

/** What is said under an invitation made beside a channel, of where the agent is. */
export function InvitedInto({ made, channel }: { made: InvitedHere; channel: string }) {
  return <p class={made.refused === null ? 'invited-into' : 'invited-into error-text'}>{invitedInto(made.invited.agent.name, channel, made.refused)}</p>;
}

/**
 * Choosing a model the way the provider's own tool offers them: its list,
 * with its usual one first. Typing a name stays possible, for a model the
 * list does not have yet, and is all there is for a provider that lists none.
 * `fresh` is where nothing is chosen yet (an agent being added, or put on
 * another program): its list's first line is then what is chosen, as it is
 * what the closed list shows, and it names the model it shows (`choices`).
 * Elsewhere an empty value is an agent given no model, shown as Default.
 * A long list shows its first lines and See more, which shows the rest in
 * place (`shortened`).
 */
export function ModelPicker({ provider, value, onChange, closed, fresh }: { provider: Provider; value: string; onChange: (model: string) => void; closed?: string | null; fresh?: boolean }) {
  const shut = !!closed;
  const [models, setModels] = useState<Model[] | null>(null);
  const [trouble, setTrouble] = useState('');
  const [typing, setTyping] = useState(false);
  // Whether the rest of a long list was asked for (`shortened`).
  const [whole, setWhole] = useState(false);
  const lists = provider.models !== 'none' && provider.available;

  const ask = (fresh: boolean) => {
    setModels(null);
    setTrouble('');
    api
      .models(provider.name, fresh)
      .then(setModels)
      .catch((err) => setTrouble(err instanceof Error ? err.message : String(err)));
  };
  useEffect(() => {
    setTyping(false);
    setWhole(false);
    if (lists) ask(false);
  }, [provider.name, lists]);
  // Once its list is read: chosen again after, Default stays chosen.
  useEffect(() => {
    const first = models && choices(models)[0];
    if (fresh && value === '' && first && first.value !== '') onChange(first.value);
  }, [models]);

  if (!lists || trouble || typing) {
    return (
      <label>
        Model (optional)
        <input value={value} disabled={shut} title={closed ?? undefined} placeholder={`${provider.title}'s own choice`} onInput={(event) => onChange(event.currentTarget.value)} />
        {trouble && <span class="muted">Its models could not be listed ({trouble}), so name one or leave it empty.</span>}
        {typing && (
          <button
            type="button"
            class="ghost link"
            onClick={() => {
              setTyping(false);
              onChange('');
            }}
          >
            Choose from its list instead
          </button>
        )}
      </label>
    );
  }
  if (models === null) {
    return (
      <label>
        Model
        <select disabled>
          <option>Asking {provider.title} which models it offers</option>
        </select>
      </label>
    );
  }
  const options = choices(models);
  const note = options.find((option) => option.value === value)?.note;
  const { shown, more } = shortened(options, value, whole);
  return (
    <label>
      Model
      <select
        disabled={shut}
        title={closed ?? undefined}
        value={offered(models, value) ? value : TYPED}
        onChange={(event) => {
          const select = event.currentTarget;
          if (select.value === TYPED) setTyping(true);
          else if (select.value === MORE) seeMore(select, () => setWhole(true));
          else onChange(select.value);
        }}
      >
        {shown.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
        {more && <option value={MORE}>See more</option>}
        <option value={TYPED}>Another model</option>
      </select>
      {note && <span class="muted">{note}</span>}
    </label>
  );
}
