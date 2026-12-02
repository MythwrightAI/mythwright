// A page's icon, drawn wherever the page is named: in the Topics panel's
// tree, on its tab, large at the head of its page, before a link to it,
// in a search's hits and in the inbox. What it is drawn with is
// `pageicon.ts`: an emoji as a letter, an icon of the client's set as its
// drawing (the set read the first time one is drawn, `iconset.ts`), in
// the colour of the text or the theme's colour it says, and a page with
// none of its own as the plain page's sheet (`signs.page`), in the colour
// of the text.
//
// Each is drawn in a square of the size asked, whatever it holds, so that
// a line keeps its place as an icon is chosen, taken away, or comes once
// the set is read.

import { useEffect } from 'preact/hooks';
import { covers } from '../holds.ts';
import { iconSet, wantIcons } from '../iconset.ts';
import { iconOfPage, pageIconOf, tagOf } from '../pageicon.ts';
import type { PageIcon } from '../pageicon.ts';
import { me } from '../store.ts';
import { topics, wantTopics } from '../topicsread.ts';
import { IconDrawing } from './mark.tsx';
import { signs } from './signs.tsx';

/** What a page's icon is called, to whoever hears it read out or points at it. */
export function iconSaid(icon: PageIcon): string {
  if (icon.kind === 'emoji') return icon.emoji;
  if (icon.kind === 'icon') return `${icon.name.replaceAll('-', ' ')}${icon.colour ? `, ${icon.colour}` : ''}`;
  return 'page';
}

/** A page's icon, `size` pixels square. */
export function PageIconDrawn({ icon, size = 15 }: { icon: PageIcon; size?: number }) {
  const name = icon.kind === 'icon' ? icon.name : null;
  useEffect(() => {
    if (name) wantIcons();
  }, [name]);
  const box = `width:${size}px;height:${size}px;--icon-size:${size}px`;
  if (icon.kind === 'emoji') {
    return (
      <span class="page-icon emoji" data-page-icon="emoji" data-icon={icon.emoji} style={box} aria-hidden="true">
        {icon.emoji}
      </span>
    );
  }
  if (icon.kind === 'icon') {
    // Until the set is read the square is kept empty, and a name it has no drawing of is the plain page's.
    const set = iconSet.value;
    const drawing = set && Object.hasOwn(set, icon.name) ? set[icon.name]![0] : null;
    if (drawing || !set) {
      return (
        <span class={icon.colour ? `page-icon drawn tag-${tagOf(icon.colour)}` : 'page-icon drawn'} data-page-icon="icon" data-icon={icon.name} data-colour={icon.colour ?? undefined} style={box} aria-hidden="true">
          {drawing && <IconDrawing name={icon.name} nodes={drawing} size={size} />}
        </span>
      );
    }
  }
  return (
    <span class="page-icon plain" data-page-icon="page" style={box} aria-hidden="true">
      {signs.page(size)}
    </span>
  );
}

/** The icon of a page said by its `icon` field. */
export function FieldIcon({ said, size }: { said: string | null | undefined; size?: number }) {
  return <PageIconDrawn icon={pageIconOf(said)} size={size} />;
}

/**
 * The icon of the page `id`, as the topics read have it: read once
 * something names a page (where whoever is signed in may read them), and
 * the plain page's until they are.
 */
export function TopicIcon({ id, size }: { id: string; size?: number }) {
  const may = covers(me.value?.principal.scopes ?? [], 'records:read');
  useEffect(() => {
    if (may) wantTopics();
  }, [may]);
  return <PageIconDrawn icon={iconOfPage(topics.value, id)} size={size} />;
}
