// The elements the client draws what somebody wrote with (`prosedrawn.ts`):
// Preact's, which keep words as words. A site draws the same with HTML as
// text instead (`topicsite.ts`).

import { Fragment, h } from 'preact';
import type { ComponentChildren } from 'preact';
import type { Maker } from '../prosedrawn.ts';

export const MADE: Maker<ComponentChildren> = {
  el: (tag, attrs, kids) => (kids ? h(tag, attrs, kids) : h(tag, attrs)),
  text: (words) => words,
  all: (kids, key) => <Fragment key={key}>{kids}</Fragment>,
};
