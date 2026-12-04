// Who a project's environments are kept to: the page's members, in the
// drawer its head's Members opens (`openPageMembers`), and an environment's
// own, a part of its drawer (`envdrawer.tsx`). Each a list of people and
// agents, a face and a name, with Remove for whoever manages them, and Add
// member, which finds a person or an agent by typing part of their name,
// as a card's Members tab does. What is worked out is `envmembers.ts`;
// what is sent is the one added or taken out, and the daemon's answer is
// read back as anything said of environments is (`envsheld.ts`).

import { useState } from 'preact/hooks';
import { call } from '../api.ts';
import { addableOf, manages, membersOf, oneSaid, pageSaid } from '../envmembers.ts';
import { pagesOf, readEnvironments } from '../envsheld.ts';
import { usePeople } from '../peopleknown.ts';
import { agents, drawer, me, toast } from '../store.ts';
import { useFocus } from '../ui.tsx';
import { Face } from './participants.tsx';
import { signs } from './signs.tsx';

/** Where who the page, or one environment, is kept to is said. */
const membersAt = (project: string, environment?: string) =>
  `/projects/${encodeURIComponent(project)}/environments/${environment ? `${encodeURIComponent(environment)}/` : ''}members`;

/** The small lock that marks what is kept to its members. */
export function KeptMark({ what }: { what: string }) {
  return (
    <span class="kept-lock envs-kept" role="img" aria-label="Members only" title={`${what} is kept to its members`}>
      {signs.lock(13)}
    </span>
  );
}

/** Opens the page's members in the drawer, as a topic's Details is opened. */
export function openPageMembers(project: string, name: string): void {
  drawer.value = { title: `Members of ${name} environments`, body: () => <PageMembers key={project} project={project} /> };
}

function PageMembers({ project }: { project: string }) {
  const members = pagesOf.value[project]?.members ?? [];
  return (
    <div class="envs-members-page" data-page-members>
      <MembersPart project={project} members={members} said={pageSaid(members)} label="the resource group's environments" />
    </div>
  );
}

/** An environment's members, a part of its drawer. */
export function EnvironmentMembers({ project, name, members }: { project: string; name: string; members: string[] | undefined }) {
  return (
    <section class="envs-part envs-members" data-env-members>
      <h3>Members</h3>
      <MembersPart project={project} environment={name} members={members ?? []} said={oneSaid(name, members)} label={name} />
    </section>
  );
}

function MembersPart({ project, environment, members, said, label }: { project: string; environment?: string; members: string[]; said: string; label: string }) {
  const people = usePeople();
  const may = manages(me.value?.principal.scopes ?? []);
  const [adding, setAdding] = useState(false);
  const shown = membersOf(members, people);
  const change = async (body: { add?: string[]; remove?: string[] }) => {
    try {
      await call('PUT', membersAt(project, environment), body);
      await readEnvironments(project);
      return true;
    } catch (err) {
      toast(err instanceof Error ? err.message : String(err), true);
      return false;
    }
  };
  return (
    <div class="envs-members-part">
      <p class="faint" data-members-said>
        {said}
      </p>
      {shown.length > 0 && (
        <ul class="envs-members-list" aria-label={`Members of ${label}`}>
          {shown.map((one) => (
            <li key={one.actor} class="envs-member" data-member={one.name}>
              <Face actor={one.actor} name={one.name} />
              <span class="envs-member-name">{one.name}</span>
              <span class="faint">{one.kind === 'agent' ? 'agent' : 'person'}</span>
              <span class="grow" />
              {may && (
                <button type="button" class="ghost" aria-label={`Remove ${one.name}`} onClick={() => void change({ remove: [one.actor] })}>
                  Remove
                </button>
              )}
            </li>
          ))}
        </ul>
      )}
      {may &&
        (adding ? (
          <Adding members={members} add={async (who) => (await change({ add: [who] })) && setAdding(false)} done={() => setAdding(false)} />
        ) : (
          <button type="button" class="envs-members-add" onClick={() => setAdding(true)}>
            + Add member
          </button>
        ))}
      {!may && <p class="faint">Whoever manages environments (who may change their secrets) says who their members are.</p>}
    </div>
  );
}

function Adding({ members, add, done }: { members: string[]; add: (who: string) => Promise<unknown>; done: () => void }) {
  const [typed, setTyped] = useState('');
  const people = usePeople();
  const box = useFocus<HTMLInputElement>();
  const offered = addableOf(typed, agents.value.map((slot) => slot.name), people, members).slice(0, 8);
  return (
    <div class="envs-members-adding">
      <input
        ref={box}
        type="text"
        aria-label="Who to add"
        placeholder="A person or an agent, by name"
        value={typed}
        onInput={(event) => setTyped(event.currentTarget.value)}
        onKeyDown={(event) => {
          if (event.key === 'Escape') (event.stopPropagation(), done());
          if (event.key === 'Enter' && offered[0]) void add(offered[0].who);
        }}
      />
      <ul class="envs-members-offered" aria-label="Who can be added">
        {offered.map((one) => (
          <li key={one.who}>
            <button type="button" class="ghost envs-members-offer" data-who={one.who} onClick={() => void add(one.who)}>
              <Face actor={one.who} name={one.name} />
              <span>{one.name}</span>
              <span class="faint">{one.kind === 'agent' ? 'agent' : 'person'}</span>
            </button>
          </li>
        ))}
        {offered.length === 0 && <li class="faint">Nobody else to add by that name.</li>}
      </ul>
    </div>
  );
}
