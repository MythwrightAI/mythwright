// What a view's tab opens (`viewmenu.ts` decides its lines): Rename in the
// tab itself, Duplicate, Share with everyone for the reader's own view where
// they may change the table, Copy link, Settings and Remove, and at its foot
// who sees the view (`whoSees`). One for a table's page and a board's.

import { useState } from 'preact/hooks';
import { viewLink } from '../address.ts';
import { isPrivate, whoSees } from '../drafts.ts';
import { titled } from '../table.ts';
import type { View } from '../table.ts';
import { renamedTo, VIEW_SAYS, viewActs } from '../viewmenu.ts';
import { copy } from './pagehead.tsx';
import { offer } from './rowmenu.tsx';
import type { Offered, Said } from './rowmenu.tsx';
import { signs } from './signs.tsx';

/** What a view's menu acts with: the views, the table, and what each line does to the view looked at. */
export interface TabActs {
  all: View[];
  of: { project: string; name: string };
  current: string;
  look: (name: string) => void;
  rename: (name: string) => void;
  duplicate: () => void;
  /** Shares the reader's own view: not given where they may not change the table. */
  share?: () => void;
  settings: () => void;
  remove?: () => void;
}

/** The view whose name is being written in its tab, from its menu's Rename: held by the page, before anything it returns early. */
export function useRenaming() {
  return useState<string | null>(null);
}

/**
 * The menu of a view's tab, opened by `onMenu`. It acts on the view looked at, as the layout panel does: the view it
 * was opened on is looked at first. `renaming` is the view whose name is being written in its tab.
 */
export function tabMenu(acts: TabActs, [renaming, setRenaming]: ReturnType<typeof useRenaming>) {
  const linesOf = (name: string): (Offered | Said)[] => {
    const one = acts.all.find((each) => each.name === name);
    const lines = viewActs(acts.all.length, !!acts.share && isPrivate(one)).map((act): Offered => {
      const line = { label: VIEW_SAYS[act] };
      if (act === 'rename') return { ...line, mark: signs.pencil(), act: () => setRenaming(name) };
      if (act === 'duplicate') return { ...line, mark: signs.copy(), act: acts.duplicate };
      if (act === 'share') return { ...line, mark: signs.share(), act: () => acts.share?.() };
      if (act === 'link') return { ...line, mark: signs.link(), act: () => void copy(viewLink(acts.of.project, acts.of.name, name), `Copied. It opens ${titled(name)} for whoever is signed in to this factory here and may read it.`) };
      if (act === 'settings') return { ...line, mark: signs.gear(), act: acts.settings };
      return { ...line, mark: signs.bin(), look: 'grave', apart: true, act: () => acts.remove?.() };
    });
    return [...lines, { said: <span class="faint view-who">{whoSees(one ?? {})}</span>, apart: true }];
  };
  const onMenu = (name: string, at: { x: number; y: number }, from: HTMLElement) => {
    if (name !== acts.current) acts.look(name);
    offer(at, linesOf(name), { from, label: `${titled(name)}: view` });
  };
  const onRenamed = (typed: string | null) => {
    const was = renaming;
    setRenaming(null);
    if (was === null || typed === null) return;
    const next = renamedTo(typed, titled(was), acts.all.filter((one) => one.name !== was).map((one) => one.name));
    if (next) acts.rename(next);
  };
  return { onMenu, renaming, onRenamed };
}
