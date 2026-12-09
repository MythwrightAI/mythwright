// The ways a link on a line of its own is shown (card 1217), as the menu at a pasted address and a block's menu offer
// them (`pasteas.ts`, `handled.ts`), with nothing of the editor in it.

/** What a link on a line of its own is shown as. */
export type LinkAs = 'mention' | 'bookmark' | 'embed' | 'url';

/** The four, in the order the menus offer them, as Notion's does. */
export const WAYS: { as: LinkAs; label: string; hint: string }[] = [
  { as: 'mention', label: 'Mention', hint: 'The page’s name among your words' },
  { as: 'bookmark', label: 'Bookmark', hint: 'A card of the page, with its picture' },
  { as: 'embed', label: 'Embed', hint: 'The page itself, in a frame' },
  { as: 'url', label: 'URL', hint: 'The address, as it is' },
];
