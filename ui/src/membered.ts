// Who opens which project and workspace (decision 0012), as whoever
// manages the factory reads and changes it: each workspace's members
// with their reach, each project's named members, and the projects
// closed to their workspace (`GET /members`). The daemon holds every
// rule; what is here only says what the rows say, and asks it to change
// them (`views/membersaccess.tsx`).

import { call } from './api.ts';

/** `whole`: every project of the workspace open to it; `named`: only the projects it is named on. */
export type Reach = 'whole' | 'named';

/** The rows, as `GET /members` answers them. */
export interface Membered {
  /** Each project's named members, as actors. */
  projects: Record<string, string[]>;
  /** Each workspace's members, as actors, with their reach. */
  workspaces: Record<string, Record<string, Reach>>;
  /** The projects closed to their workspace: only who is named on one opens it. */
  closed: string[];
}

/** What an invitation gives whoever it lets in: a workspace, their reach in it, and the projects of it they are named on. */
export interface Granted {
  workspace: string;
  reach: Reach;
  projects: string[];
}

/** A workspace as this reads it: its id, what it is called, its projects. */
export interface Spaced {
  id: string;
  name: string;
  projects: string[];
}

const at = encodeURIComponent;

export const membered = {
  read: () => call<Membered>('GET', '/members'),
  /** Names somebody on a project, or takes them off it. */
  name: (project: string, member: string, named: boolean) =>
    call<unknown>(named ? 'PUT' : 'DELETE', `/projects/${at(project)}/members/${at(member)}`),
  /** Makes somebody a member of a workspace with a reach, changes it, or (`null`) takes them out. */
  put: (workspace: string, member: string, reach: Reach | null) =>
    reach ? call<unknown>('PUT', `/workspaces/${at(workspace)}/members/${at(member)}`, { reach }) : call<unknown>('DELETE', `/workspaces/${at(workspace)}/members/${at(member)}`),
  /** Opens a project to its workspace's `whole` members, or closes it to them. */
  open: (project: string, open: boolean) => call<unknown>('PATCH', `/projects/${at(project)}/reach`, { open_to_workspace: open }),
  /** An invitation for a person to register; where `grant` says, what they open once they are in; and the groups, by id, they are put in as they accept it (card 1065). */
  invite: (grant: Granted | null, groups: string[] = []) => call<{ code: string }>('POST', '/invites', { ...(grant ?? {}), ...(groups.length ? { groups } : {}) }),
};

/** The member's reach in a workspace, given to them directly; `null` where they are no member of it. */
export function reachOf(kept: Membered, workspace: string, member: string): Reach | null {
  return kept.workspaces[workspace]?.[member] ?? null;
}

/** Whether the member is named on the project directly. */
export function namedOn(kept: Membered, project: string, member: string): boolean {
  return (kept.projects[project] ?? []).includes(member);
}

/** Whether a project is open to its workspace's `whole` members. */
export function openToWorkspace(kept: Membered, project: string): boolean {
  return !kept.closed.includes(project);
}

/** Whether the member opens a project by what is given them directly: named on it, or `whole` in its workspace where it is open to it. */
export function opensDirectly(kept: Membered, space: Spaced, project: string, member: string): boolean {
  return namedOn(kept, project, member) || (reachOf(kept, space.id, member) === 'whole' && openToWorkspace(kept, project));
}

/**
 * What is said of a member's access on their line: an admin opens
 * everything; anybody else, how many of the projects there are they open
 * by what is given them directly (a group may give more).
 */
export function accessSaid(kept: Membered, spaces: Spaced[], member: string, admin: boolean): string {
  if (admin) return 'Opens everything: an admin is no boundary';
  const all = spaces.flatMap((space) => space.projects.map((project) => ({ space, project })));
  const opened = all.filter(({ space, project }) => opensDirectly(kept, space, project, member)).length;
  if (all.length === 0) return 'No project yet';
  if (opened === all.length) return 'Opens every project';
  if (opened === 0) return 'Opens no project';
  return `Opens ${opened} of ${all.length} projects`;
}

/**
 * What an invitation asked in the form comes to: nothing said is `null`
 * (whole in every workspace, as everybody was before invitations said
 * where); a workspace with projects named is `named` unless the form
 * says otherwise, as the daemon takes it.
 */
export function grantOf(workspace: string, reach: Reach | '', projects: string[]): Granted | null {
  if (!workspace) return null;
  return { workspace, reach: reach || (projects.length ? 'named' : 'whole'), projects };
}

/** What the invitation lets its person open, said under the form before it is made. */
export function grantSaid(grant: Granted | null, spaces: Spaced[]): string {
  if (!grant) return 'Every workspace, every project open to it: as everybody here before invitations said where.';
  const name = spaces.find((space) => space.id === grant.workspace)?.name ?? grant.workspace;
  const list = grant.projects.join(', ');
  if (grant.reach === 'whole') return `${name}: every project of it open to its workspace${list ? `, and ${list}` : ''}.`;
  return list ? `${name}: only ${list}.` : `${name}: only the projects they are named on, none yet.`;
}
