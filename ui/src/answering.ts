// What a box written in does when a command is run on it: each kind of box
// (the composer, a document's editor, a box written as a document) says so
// for its element as it is made, and is forgotten as it goes. A command run
// from its keys or from the palette (`commandlist.ts`) finds the box the
// keyboard is in, or was in when the palette opened, by walking up from it.
// Nothing here knows any box, so a box's module asks nothing else of the
// client by saying what it does.

import type { Tool } from './format.ts';

export interface Answers {
  /** Uses a formatting tool on what is chosen in it; whether it has that tool. */
  tool?(tool: Tool): boolean;
  /** Begins a comment on the words chosen; whether it could. */
  comment?(): boolean;
  /** Asks an agent for a visual of the words chosen (a topic's article); whether it could. */
  visualise?(): boolean;
  /** Shows the text of the table, diagram or box drawn where the caret is, or draws again the one being written; whether there was one. */
  drawn?(): boolean;
  /** Gives it the keyboard again, what was chosen in it chosen. */
  focus?(): void;
}

const answering = new Map<Element, Answers>();

/** Says what `element` does, until the function this hands back is called. */
export function answers(element: Element, what: Answers): () => void {
  answering.set(element, what);
  return () => {
    if (answering.get(element) === what) answering.delete(element);
  };
}

/** What the box `element` is in does, where it is in one that said. */
export function answerOf(element: Element | null): Answers | null {
  for (let at: Element | null = element; at; at = at.parentElement) {
    const found = answering.get(at);
    if (found) return found;
  }
  return null;
}
