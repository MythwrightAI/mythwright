// What is typed that turns into a block or a mark as it is typed, in a
// document's editor and in a box of Markdown alike (`prosemirror.ts`,
// `boxed.ts`): `# ` a heading, `- ` a list, `> ` a quote, `**…**` bold.

import { setBlockType } from 'prosemirror-commands';
import { InputRule, textblockTypeInputRule, wrappingInputRule } from 'prosemirror-inputrules';
import type { MarkType } from 'prosemirror-model';
import type { Command } from 'prosemirror-state';
import { schema } from './markdown.ts';

const { nodes, marks } = schema;

/** Text between two markers becomes marked text: `**this**` becomes bold. */
function markRule(pattern: RegExp, mark: MarkType): InputRule {
  return new InputRule(pattern, (state, match, start, end) => {
    const inner = match[2];
    if (!inner) return null;
    const from = start + (match[1]?.length ?? 0);
    return state.tr.replaceWith(from, end, schema.text(inner, [mark.create()])).removeStoredMark(mark);
  });
}

/** What a line begun so becomes: a heading, a list, a quote, code, a divider. */
export const blockRules: InputRule[] = [
  textblockTypeInputRule(/^(#{1,3})\s$/, nodes.heading, (match) => ({ level: match[1]!.length })),
  // A list that is typed is a tight one, its items on consecutive lines,
  // which is how a person writes a list in a file.
  wrappingInputRule(/^\s*[-+*]\s$/, nodes.bullet_list, () => ({ tight: true })),
  wrappingInputRule(/^(\d+)\.\s$/, nodes.ordered_list, (match) => ({ order: Number(match[1]), tight: true })),
  wrappingInputRule(/^\s*>\s$/, nodes.blockquote),
  textblockTypeInputRule(/^```$/, nodes.code_block),
  new InputRule(/^(?:---|___)$/, (state, _match, start, end) => {
    const rule = nodes.horizontal_rule.create();
    return state.tr.replaceWith(start - 1, end, [rule, nodes.paragraph.create()]);
  }),
];

/** What words between marks become: bold, italic, code. */
export const markRules: InputRule[] = [
  markRule(/(^|[^*])\*\*([^*]+)\*\*$/, marks.strong),
  markRule(/(^|[^*_])[*_]([^*_]+)[*_]$/, marks.em),
  markRule(/(^|[^`])`([^`]+)`$/, marks.code),
];

/** At the very start of a heading, a quote or code, backspace makes it plain text again. */
export const backToText: Command = (state, dispatch) => {
  const { $from, empty } = state.selection;
  if (!empty || $from.parentOffset > 0 || $from.parent.type === nodes.paragraph) return false;
  if (!$from.parent.isTextblock) return false;
  return setBlockType(nodes.paragraph)(state, dispatch);
};
