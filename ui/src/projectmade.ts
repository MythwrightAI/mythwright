// Who made a project, through which door and when, as its page says it under its name (card 1462). The daemon keeps
// who as an actor and the door in words (`the client`, `the command line`, `the API`, `the bot`, `blueprint <name>`);
// this says them for whoever reads, naming them as themselves where it was them.

/** Who `actor` is, as a sentence says it to whoever reads, who is `me`. */
export function maker(actor: string, me: string | null): string {
  if (me && actor === me) return 'you';
  const [kind, ...rest] = actor.split(':');
  const id = rest.join(':');
  if (kind === 'agent') return id;
  if (kind === 'key') return `a key (${id})`;
  if (kind === 'user') return 'somebody else';
  return actor;
}

/** What a project's page says of its making, or nothing where it was made before that was kept. */
export function madeSaid(project: { made_by?: string; made_through?: string }, me: string | null, when: string): string | null {
  const by = project.made_by ?? '';
  if (!by) return null;
  const through = project.made_through ? `, through ${project.made_through}` : '';
  return `Made by ${maker(by, me)}${through}, ${when}`;
}
