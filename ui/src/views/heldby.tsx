// Groups at the door and on view (card 1065), over `heldby.ts`: the
// groups a person or an agent is in, said on their line in Members and in
// their details, with which group gives each scope they hold and what
// leaving each takes; and the groups chosen where an agent is added or a
// person invited. What a group holds is said only to whoever manages the
// factory, as the daemon says it to them alone. The daemon holds every
// rule: a group whoever chooses does not hold all of is closed here
// saying why, and what it refuses is said in its sentence.

import { useEffect, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { heldOnce } from '../elevate.ts';
import { type Whence, groupsKnown, groupsOf, holdsKnown, loses, losesSaid, readGroups, toggled, whence, whenceSaid } from '../heldby.ts';
import { addClosed, mayManage } from '../peoplegroups.ts';
import { me, meta } from '../store.ts';
import { useEvents } from '../ui.tsx';

/** The groups, read once by whatever shows them first and again as one is changed. */
export function useGroups() {
  useEffect(() => {
    if (groupsKnown.peek() === null) void readGroups();
  }, []);
  useEvents('identity.group.*', () => void readGroups(), [], () => void readGroups());
  return groupsKnown.value ?? [];
}

/** The groups `actor` is in, as words on their line; nothing where they are in none. */
export function GroupsLine({ actor }: { actor: string }) {
  const theirs = groupsOf(actor, useGroups());
  if (theirs.length === 0) return null;
  const names = theirs.map((group) => group.name);
  return (
    <span class="held-groups-line faint truncate" data-groups={names.join(',')} title={`In the groups ${names.join(', ')}`}>
      <span class="held-groups-word">{names.length === 1 ? 'Group' : 'Groups'}</span> {names.join(' · ')}
    </span>
  );
}

/**
 * Somebody's groups, in their details: each with what it gives and what leaving it would take, and each scope they
 * hold with where it comes from. `own` is what they hold of their own (an agent's slot, a person's role and what they
 * were given); `null` where it is not known to whoever reads, who is then told the groups' names alone.
 */
export function HeldBy({ actor, own, person = false }: { actor: string; own: string[] | null; person?: boolean }) {
  const theirs = groupsOf(actor, useGroups());
  const known = own !== null && holdsKnown(theirs);
  const rows: Whence[] = known ? whence(own, theirs) : [];
  const owned = person ? 'their own' : 'its own';
  return (
    <section class="held-by" aria-label="Groups">
      <h3>Groups</h3>
      {theirs.length === 0 ? (
        <p class="faint held-by-none">In no group. A group's people and agents each hold what it holds beside their own.</p>
      ) : (
        <ul class="held-by-groups">
          {theirs.map((group) => (
            <li key={group.id} class="held-by-group" data-group={group.name}>
              <strong>{group.name}</strong>
              {known && (
                <span class="muted held-by-gives">
                  {' '}
                  gives {(group.holds ?? []).join(', ') || 'nothing'}. {losesSaid(loses(group, own, theirs))}
                </span>
              )}
            </li>
          ))}
        </ul>
      )}
      {known && theirs.length > 0 && (
        <table class="held-by-table">
          <caption class="faint">Where each scope {person ? 'they hold' : 'it holds'} comes from</caption>
          <tbody>
            {rows.map((one) => (
              <tr key={one.scope} data-scope={one.scope} data-own={one.own ? 'yes' : 'no'}>
                <th scope="row">{one.scope}</th>
                <td>{whenceSaid(one, owned)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
}

/**
 * The groups a newcomer is put in, chosen at the door that adds an agent or invites a person: offered to whoever
 * manages the factory, each closed where they do not hold all it holds. Nothing where there is no group.
 */
export function GroupsPick({ chosen, onChange, who }: { chosen: string[]; onChange: (chosen: string[]) => void; who: 'agent' | 'person' }) {
  const groups = useGroups();
  const mine = heldOnce(me.value?.principal);
  if (!mayManage(mine) || groups.length === 0) return null;
  const areas = meta.value?.scopes ?? [];
  const sorted = [...groups].sort((one, other) => one.name.localeCompare(other.name));
  return (
    <fieldset class="groups-pick">
      <legend>Groups</legend>
      <p class="muted groups-pick-said">
        {who === 'agent' ? 'It holds' : 'They hold'} what each group chosen holds beside {who === 'agent' ? 'its' : 'their'} own{who === 'person' ? ', from when they accept the invitation' : ''}.
      </p>
      {sorted.map((group) => {
        const closed = addClosed(mine, group, areas);
        return (
          <label key={group.id} class="groups-pick-one" data-group={group.name} title={closed ?? undefined}>
            <input type="checkbox" disabled={!!closed} checked={chosen.includes(group.id)} onChange={(event) => onChange(toggled(chosen, group.id, event.currentTarget.checked))} />
            <span class="groups-pick-name">{group.name}</span>
            {group.holds && <span class="faint groups-pick-holds">{group.holds.join(', ') || 'nothing beyond their own'}</span>}
          </label>
        );
      })}
    </fieldset>
  );
}

/**
 * A person's groups in their details: what they hold of their own (their role's and what they were given) is said to
 * whoever manages the factory (`own` of `/api/accounts`), who is told where each scope comes from; anybody else, the
 * groups' names.
 */
export function PersonHeldBy({ actor }: { actor: string }) {
  const manages = mayManage(heldOnce(me.value?.principal));
  const [own, setOwn] = useState<string[] | null>(null);
  const read = () => {
    if (!manages) return;
    const id = actor.replace(/^user:/, '');
    void api.accounts().then(
      (answer) => setOwn((answer.accounts as { id: string; own?: string[] }[]).find((one) => one.id === id)?.own ?? null),
      () => setOwn(null),
    );
  };
  useEffect(read, [actor, manages]);
  useEvents(['identity.given', 'identity.taken'], read, [actor, manages]);
  return <HeldBy actor={actor} own={own} person />;
}
