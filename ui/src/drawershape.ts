// What the drawer holds: the shape `store.ts`'s `drawer` signal is given, kept apart so that the store stays
// under the size it is held to.

import type { ComponentChildren } from 'preact';
import type { Paged } from './drawerpage.ts';

export interface Drawer {
  title: string;
  /** What it holds says its own name, at its top (a document peeked at from its library): its head says it no again. */
  untitled?: boolean;
  body: () => ComponentChildren;
  /** Where what it holds has a page of its own, which its head offers to open it on in a tab (`drawerpage.ts`). */
  page?: Paged;
  /**
   * Of something that can be taken away (a record, something running): whether it is gone, asked as the drawer is
   * given back to its tab, which then puts it away (`drawerkept.ts`).
   */
  gone?: () => Promise<boolean>;
}
