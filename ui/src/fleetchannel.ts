// A channel several projects' fleets share: which project a line said there
// is of, where that is to be shown, and which channels a project being added
// may have its fleet report in.
//
// A fleet's bot and its agents say, with each message, the project it is
// about (`about`). In a project's own channel that goes without saying; in a
// channel the fleets of several projects share (a workspace's), it is what
// tells one project's lines from another's, so it is shown beside who said
// it, by what the project is called. Nothing on what a person said, nor on a
// message a program from before kept.

/** What a message says it is about, as it is read. */
export interface About {
  about?: string | null;
}

/** The project a message is shown to be of: by what it is called, else its id; nothing where the channel is that project's own, or it says none. */
export function aboutShown(message: About, channelProject: string | null | undefined, called: (project: string) => string | undefined): string | null {
  const about = message.about ?? null;
  if (!about || about === channelProject) return null;
  return called(about) ?? about;
}

/** Whether two messages one after another are of the same project, so that the second may read as part of the first. */
export function sameAbout(one: About, other: About): boolean {
  return (one.about ?? null) === (other.about ?? null);
}

/** A channel as these read it. */
export interface Offered {
  id: string;
  name: string;
  project?: string | null;
  kept?: boolean;
  conversation?: boolean;
  archived?: unknown;
}

/**
 * The channels a new project's fleet is offered to report in, in the place of one of its own: a workspace's, open to
 * everybody and not archived, as the daemon takes them, by name. Another project's own is that project's, and is not
 * offered, though the daemon would take it where asked by name (`project create --channel`).
 */
export function reportable<T extends Offered>(channels: T[]): T[] {
  return channels.filter((one) => !one.project && !one.kept && !one.conversation && !one.archived).sort((a, b) => a.name.localeCompare(b.name));
}
