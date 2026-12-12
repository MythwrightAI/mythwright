// What the daemon says of agents and what they run on: an agent (its slot), the programs it can run on and how much
// each may do unasked, the secrets the factory keeps, the packages installed and the models a program offers. Out of
// `api.ts`, which offers each under the name it had.

import type { Origin } from '../came.ts';
import type { Seen } from '../sees.ts';
import type { ActionSpec } from './running.ts';

export interface Slot {
  name: string;
  adapter: string;
  model: string | null;
  project: string | null;
  role?: string; // the role it is in within its project's team (`tutor`, `worker`), where it has one
  /** Of an external agent, the program it works with as a word somebody gave (card 1346); empty for none known, and for one this factory starts. */
  program?: string;
  instructions: string;
  scopes: string[];
  permission_mode: string;
  /** Whether its program is started behind a wall, shown its work and little else of the device. */
  wall?: boolean;
  /** What else it is shown there, to read and to change. */
  reads?: string[];
  changes?: string[];
  /** What it may do with its project's repository there: `off`, `read`, `commit` or `write`. */
  git?: string;
  /** What its program sees of this device as walls are held while the daemon runs, in its words (`ui/src/sees.ts`). */
  sees?: Seen;
  /** What its model is called, as far as the daemon knows without asking its program. */
  model_name?: string | null;
  /** Whether its program may use the web unasked; a daemon from before says nothing. */
  web?: boolean;
  commands?: string[]; // the commands it may run unasked on `edit`; a daemon from before says nothing
  /** The key of what is running that brings it up and counts it (a fleet, by its row), where something does. */
  held_by?: string;
  /** What stopping it does to what waits for it (`fail`, `keep`, `hand_on`); a daemon from before says nothing. */
  on_stop?: string;
  /** Where it works being of no project: `asked`, the project of what it is asked about, or `own`, its own folder. */
  works?: 'own' | 'asked';
  /** The blueprints it activates beyond the hard rules (card 1204); nothing for one nothing here starts, or a daemon from before. */
  activates?: import('../activated.ts').Activates;
  active: boolean;
  created: number;
  updated: number;
}
/** Something an agent can run on: an installed extension, a configured program, or the built-in assistant. */
export interface Provider {
  name: string;
  title: string;
  description: string;
  kind: 'extension' | 'command' | 'builtin';
  /** Whether its program is installed on the daemon's device. */
  available: boolean;
  /** How its models are known: asked of its program, listed by its package, or not at all. */
  models: 'asked' | 'listed' | 'none';
  permissions?: string[]; // the permission modes an agent on it can be held to
  modes?: import('../programmodes.ts').ProgramMode[]; // its program's own approval modes, in its words (`programmodes.ts`)
  commands?: { held: boolean; says: string }; // what a slot's list of commands is to its program (card 483)
}
/** How much an agent may do unasked: `read`, `edit` or `full`, and what each means. */
export interface PermissionMode {
  name: string;
  means: string;
}
/** A secret the factory keeps, by name, and what names it. What it is, nothing says. */
export interface Secret {
  name: string;
  /** When it was set, and nothing for one that is named somewhere and was never set. */
  set: number | null;
  set_by: string | null;
  kept: boolean;
  named: {
    agents: { name: string; project: string | null; variable: string; active: boolean }[];
    services: { name: string; instance: string; project: string | null; variable: string }[];
    instances: { id: string; blueprint: string; key: string | null; project: string | null }[];
  };
}

export interface Extension {
  name: string;
  title: string;
  description: string;
  /** The program it runs (none, for a package that names none), and whether that is installed on the daemon's device. */
  program: string;
  available: boolean;
  /** What the package says to someone who does not have its program. */
  install: string;
  /** What its program may take of the environment of whoever runs the daemon, as its manifest declares; none from a daemon from before. */
  variables?: string[];
  /** Whether agents can run on it. */
  agent: boolean;
  /** The actions it brings, each a way its program is run, described as every action is. */
  actions: ActionSpec[];
  /** The blueprints it brings, each by the name it is found by (`<package>/<name>`); none from a daemon from before. */
  blueprints?: string[];
  /** Installed, and not the one of its name that came with this version; `differs` says where (`came.ts`). */
  behind?: boolean;
  differs?: { words: string };
  /** Its version, as its manifest says it, and what it needs of the program's and other packages'; none from a daemon from before. */
  version?: string | null;
  requires?: { version: string | null; packages: Record<string, string> } | null;
  /** Where an installed one came from (`came.ts`); none for one installed before that was kept. */
  origin?: Origin | null;
}
export interface Model {
  id: string;
  label: string;
  note: string;
  /** The one the provider uses when none is named. */
  default: boolean;
}
