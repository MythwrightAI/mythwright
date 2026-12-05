// The start screen a window shows where no tab is open, as the daemon hands it (`shaped::started`, `GET
// /api/parts/start`): what the factory's own file `start/screen.toml` of its application project says, or the screen as
// it ships where that cannot be read, with why. Here is what is handed, read with nothing of the page in it, and which
// of a command's keys a button shows.

import type { Binding } from './commands.ts';

export interface Button {
  command: string;
  /** What the button says in place of the command's name. */
  label: string | null;
}

export type Section =
  | { kind: 'buttons'; title: string | null; buttons: Button[] }
  | { kind: 'recent' | 'pinned'; title: string | null; count: number }
  | { kind: 'setup'; title: string | null };

export interface Screen {
  header: { mark: boolean; title: string | null; words: string | null };
  sections: Section[];
}

export interface Started {
  /** Where the file is in the application project. */
  path: string;
  /** The application project, where there is one. */
  project: string | null;
  /** `shipped`, `own`, or `refused` where the file cannot be read and the screen is shown as it ships. */
  standing: 'shipped' | 'own' | 'refused';
  /** Why the file is not shown, a sentence, where it is not. */
  why: string | null;
  version: string;
  screen: Screen;
}

const text = (value: unknown): string | null => (typeof value === 'string' && value.trim() !== '' ? value : null);

/** A section as handed, or nothing where it is no section this client draws. */
function sectionOf(value: unknown): Section | null {
  if (!value || typeof value !== 'object') return null;
  const said = value as Record<string, unknown>;
  const title = text(said.title);
  switch (said.kind) {
    case 'buttons': {
      const buttons = Array.isArray(said.buttons)
        ? said.buttons.flatMap((one): Button[] => {
            const command = one && typeof one === 'object' ? text((one as Record<string, unknown>).command) : null;
            return command ? [{ command, label: text((one as Record<string, unknown>).label) }] : [];
          })
        : [];
      return { kind: 'buttons', title, buttons };
    }
    case 'recent':
    case 'pinned': {
      const count = typeof said.count === 'number' && Number.isInteger(said.count) && said.count > 0 ? said.count : 6;
      return { kind: said.kind, title, count };
    }
    case 'setup':
      return { kind: 'setup', title };
    default:
      return null;
  }
}

/** What the daemon handed, read: nothing where it is no start screen. */
export function startedOf(value: unknown): Started | null {
  if (!value || typeof value !== 'object') return null;
  const said = value as Record<string, unknown>;
  const screen = said.screen as Record<string, unknown> | undefined;
  if (!screen || typeof screen !== 'object' || !Array.isArray(screen.sections)) return null;
  const header = (screen.header && typeof screen.header === 'object' ? screen.header : {}) as Record<string, unknown>;
  const standing = said.standing === 'own' || said.standing === 'refused' ? said.standing : 'shipped';
  return {
    path: text(said.path) ?? 'start/screen.toml',
    project: text(said.project),
    standing,
    why: text(said.why),
    version: text(said.version) ?? '',
    screen: {
      header: { mark: header.mark !== false, title: text(header.title), words: text(header.words) },
      sections: screen.sections.map(sectionOf).filter((one): one is Section => one !== null),
    },
  };
}

/**
 * The keys a button shows for its command: of those it is bound to, the first that is heard wherever the keyboard is
 * (`anywhere`), else the first; nothing where it is bound to none.
 */
export function keysOf(bound: Binding[]): string | null {
  return (bound.find((one) => one.context === 'anywhere') ?? bound[0])?.keys ?? null;
}
