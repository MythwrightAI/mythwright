// What the daemon hands of the language beyond what the client's first
// shapes of it say (`api.ts`): each thing here is in what
// `/api/blueprints/language` answers, and is read through these.
//
// They are apart from those shapes because that file is at its ceiling,
// and because only the editor's card about a word reads them.

import type { ActionSpec, BlueprintLanguage, EventSpec, LanguageField, LanguageShape } from '../api.ts';

/** A whole blueprint a word or an action is shown by, where the daemon says one (`blueprint::vocabulary::shown`). */
export interface Shown {
  example?: string;
}

/** A field with what goes after it said in words, as the daemon says it (`blueprint::vocabulary::after`), and its example. */
export type ToldField = LanguageField & Shown & { after?: string };

/** An action with what it says it makes (and the argument that, said, has its rows set what something does), which of its arguments are a command it runs, the blueprints it reaches by a name of its own, and its example. */
export type ToldAction = ActionSpec & Shown & { makes?: { what: string; named: string; setting?: string }; runs?: string[]; reaches?: string[] };

/** An event with who may hear it: the scope whose holder is told of it, empty for anybody signed in. */
export type ToldEvent = EventSpec & { hears?: string | null };

/** The language as it is handed whole. */
export type ToldLanguage = Omit<BlueprintLanguage, 'shapes' | 'actions' | 'events' | 'names' | 'functions'> & {
  /** Each mapping with what it is for (`help`), from a daemon that says it, and its example. */
  shapes: (Omit<LanguageShape, 'fields'> & Shown & { help?: string; fields: ToldField[] })[];
  actions: ToldAction[];
  events?: ToldEvent[];
  names: (BlueprintLanguage['names'][number] & Shown)[];
  functions: (BlueprintLanguage['functions'][number] & { example?: string | null })[];
};

/** What goes after a field, in the daemon's words; nothing from a daemon that does not say. */
export function afterOf(field: LanguageField): string {
  return (field as ToldField).after ?? '';
}
