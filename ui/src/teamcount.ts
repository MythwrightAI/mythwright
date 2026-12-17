// A row of a project's team (the table the `team` setting keeps, `agents`) as the client reads it: how many agents it
// asks for, the role they are in, and what it is called (card 1460). The fleet reads a count it is not given as one.

/** What a team's row holds that is read here. */
export interface TeamRowLike {
  id: string;
  data: Record<string, unknown>;
}

/** How many agents the row asks for: what it says, else one, as the fleet reads it. */
export function teamCount(row: TeamRowLike): number {
  const said = row.data.count;
  if (said === null || said === undefined || said === '') return 1;
  const count = Number(said);
  return Number.isFinite(count) ? count : 1;
}

/** The role the row's agents are in, which an agent's own `role` names: what it says, else what it is called. */
export function teamRole(row: TeamRowLike): string {
  const role = String(row.data.role ?? '').trim();
  return role || teamTitle(row);
}

/** What the row is called. */
export function teamTitle(row: TeamRowLike): string {
  return String(row.data.title ?? '').trim() || row.id;
}

/** The row of `rows` an agent in `role` was brought up by; none where it is in no role or no row is of it. */
export function teamRowOf<R extends TeamRowLike>(rows: readonly R[], role: string | null | undefined): R | null {
  if (!role) return null;
  return rows.find((row) => teamRole(row) === role) ?? null;
}

/** How many of `agents` a row of `project`'s team has running: those of its role there that are not stopped. */
export function runningOf(agents: readonly { project: string | null; role?: string; active: boolean }[], project: string, row: TeamRowLike): number {
  const role = teamRole(row);
  return agents.filter((agent) => agent.project === project && agent.role === role && agent.active).length;
}
