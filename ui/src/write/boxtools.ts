// The tools a box written as a document offers (`boxed.ts`), apart from the editor's code that applies them
// (`tooled.ts`), so that the box drawn before its editor is fetched names them without fetching it (card 1321).

import type { Tool } from '../format.ts';

/** The tools a box written as a document offers, in the composer's order. */
export const BOX_TOOLS: Tool[] = ['bold', 'italic', 'link', 'numbers', 'bullets', 'quote', 'code', 'block', 'text', 'h1', 'h2', 'h3'];
