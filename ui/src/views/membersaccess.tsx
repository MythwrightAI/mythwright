// Who opens what (decision 0012), on the Members page's People tab for
// whoever manages the factory: under each person what they open, said in
// a line and changed in place (their reach in each workspace, the
// projects they are named on); a panel of the projects, each open to
// "Everyone in the workspace" or to who is named on it alone; and where
// an invitation lets its person in (`invite.tsx`). Admins open
// everything, and the panel says so: they are no boundary.
//
// The daemon holds every rule; this only says what the rows say
// (`membered.ts`) and asks it to change them. Read once and again as
// something is said of a member, a workspace or a project; nothing polls.

import { useEffect, useRef, useState } from 'preact/hooks';
import { type Membered, type Reach, type Spaced, accessSaid, grantOf, grantSaid, membered, namedOn, openToWorkspace, reachOf } from '../membered.ts';
import { workspaces } from '../spaces.ts';
import { attempt } from '../store.ts';
import { useEvents } from '../ui.tsx';

/** The rows of who opens what, read now and again as they change; `null` until read, or where they could not be. */
export function useMembered(manages: boolean): Membered | null {
  const [kept, setKept] = useState<Membered | null>(null);
  const asked = useRef(0);
  const read = () => {
    if (!manages) return;
    const nth = ++asked.current;
    void membered
      .read()
      .then((answer) => nth === asked.current && setKept(answer))
      .catch(() => nth === asked.current && setKept(null));
  };
  useEffect(read, [manages]);
  useEvents(['identity.member.*', 'workspace.*', 'project.created', 'project.removed'], read);
  return kept;
}

/** The workspaces as this reads them, by name. */
export function spaced(): Spaced[] {
  return workspaces.value.map(({ id, name, projects }) => ({ id, name, projects })).sort((a, b) => a.name.localeCompare(b.name));
}

/** The projects, a workspace at a time, each open to everyone in its workspace or only to who is named on it; and the admins' note. */
export function AccessPanel({ kept }: { kept: Membered }) {
  const spaces = spaced();
  return (
    <div class="panel members-access" role="region" aria-label="Who opens what">
      <div class="panel-head">
        <h2 class="grow">Who opens what</h2>
      </div>
      <p class="muted members-access-said">
        A project is opened by who is named on it, and by everyone in its workspace while it is open to them. What somebody holds says what they may do there, and not
        where.
      </p>
      <p class="members-admins" role="note">
        Admins open everything, whatever is set here: an admin is no boundary. Each change is an event that says who made it.
      </p>
      {spaces.map((space) => (
        <div class="members-space" key={space.id} data-workspace={space.id}>
          <h3>{space.name}</h3>
          {space.projects.length === 0 ? (
            <p class="faint">No project yet.</p>
          ) : (
            <ul>
              {space.projects.map((project) => (
                <li key={project} class="members-project" data-project={project}>
                  <span class="grow truncate">{project}</span>
                  <label>
                    <input
                      type="checkbox"
                      checked={openToWorkspace(kept, project)}
                      onChange={(event) => void attempt(() => membered.open(project, event.currentTarget.checked))}
                    />{' '}
                    Everyone in the workspace
                  </label>
                  <span class="faint">{(kept.projects[project] ?? []).length} named</span>
                </li>
              ))}
            </ul>
          )}
        </div>
      ))}
    </div>
  );
}

/** What is said on a person's line of what they open. */
export function AccessLine({ kept, member, admin }: { kept: Membered; member: string; admin: boolean }) {
  return <span class="faint person-access">{accessSaid(kept, spaced(), member, admin)}</span>;
}

const REACHES: [Reach | '', string][] = [
  ['', 'Not a member'],
  ['whole', 'Every project open to it'],
  ['named', 'Only the projects named'],
];

/** A person's access, changed in place: their reach in each workspace and the projects they are named on. */
export function PersonAccess({ kept, member, name, admin }: { kept: Membered; member: string; name: string; admin: boolean }) {
  const spaces = spaced();
  return (
    <div class="person-access-edit" role="group" aria-label={`What ${name} opens`}>
      {admin && <p class="members-admins">{name} is an admin, and opens everything whatever is set here.</p>}
      {spaces.map((space) => {
        const reach = reachOf(kept, space.id, member);
        return (
          <div class="person-space" key={space.id} data-workspace={space.id}>
            <label class="row">
              <strong class="grow">{space.name}</strong>
              <select
                aria-label={`${name} in ${space.name}`}
                value={reach ?? ''}
                onChange={(event) => void attempt(() => membered.put(space.id, member, (event.currentTarget.value || null) as Reach | null))}
              >
                {REACHES.map(([value, said]) => (
                  <option key={value} value={value}>
                    {said}
                  </option>
                ))}
              </select>
            </label>
            {space.projects.map((project) => (
              <label class="person-project" key={project} data-project={project}>
                <input type="checkbox" checked={namedOn(kept, project, member)} onChange={(event) => void attempt(() => membered.name(project, member, event.currentTarget.checked))} />{' '}
                Named on {project}
                {reach === 'whole' && openToWorkspace(kept, project) && !namedOn(kept, project, member) && <span class="faint"> (opened as everyone in the workspace)</span>}
              </label>
            ))}
          </div>
        );
      })}
    </div>
  );
}

/** What the invitation's choices are, as the form holds them: nothing said is every workspace. */
export interface Asked {
  workspace: string;
  reach: Reach | '';
  projects: string[];
}

/** Where an invitation lets its person in: nothing said (every workspace), or a workspace, a reach and projects of it. */
export function InviteWhere({ grant, set }: { grant: Asked; set: (now: Asked) => void }) {
  const spaces = spaced();
  const space = spaces.find((one) => one.id === grant.workspace);
  const made = grantOf(grant.workspace, grant.reach, grant.projects);
  return (
    <details class="invite-where">
      <summary>Let in to: {grantSaid(made, spaces)}</summary>
      <div class="stack invite-where-choices">
        <label class="row">
          <span class="grow">Workspace</span>
          <select aria-label="Workspace they are let in to" value={grant.workspace} onChange={(event) => set({ workspace: event.currentTarget.value, reach: '', projects: [] })}>
            <option value="">Every workspace</option>
            {spaces.map((one) => (
              <option key={one.id} value={one.id}>
                {one.name}
              </option>
            ))}
          </select>
        </label>
        {space && (
          <label class="row">
            <span class="grow">Reach</span>
            <select aria-label="How far they reach in it" value={grant.reach} onChange={(event) => set({ ...grant, reach: event.currentTarget.value as Reach | '' })}>
              <option value="">{grant.projects.length ? 'Only the projects named' : 'Every project open to it'} (as said)</option>
              <option value="whole">Every project open to it</option>
              <option value="named">Only the projects named</option>
            </select>
          </label>
        )}
        {space?.projects.map((project) => (
          <label key={project} class="invite-project" data-project={project}>
            <input
              type="checkbox"
              checked={grant.projects.includes(project)}
              onChange={(event) =>
                set({ ...grant, projects: event.currentTarget.checked ? [...grant.projects, project] : grant.projects.filter((one) => one !== project) })
              }
            />{' '}
            {project}
          </label>
        ))}
      </div>
    </details>
  );
}
