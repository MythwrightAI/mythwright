// A page's icon at the head of its page, large, above its title, as
// Notion has it; and where it is chosen. For whoever may change the page,
// the icon is a button that opens the picker (`IconPicker`, with emoji
// beside the icons of the set, a box to find one in and Remove); a page
// with no icon of its own has Add icon there instead, shown where the
// head is pointed at (and always under a finger, which points at
// nothing), in room kept for it so that nothing moves as it shows. For
// whoever may not, the icon is drawn and nothing more, and a page with
// none has nothing there.
//
// A choice is a change of the topic's `icon` field, through the door any
// record is changed by, with its line of history (`set` of the page).

import type { ComponentChildren } from 'preact';
import { useRef, useState } from 'preact/hooks';
import { pageIconOf } from '../pageicon.ts';
import type { TopicWhole } from '../topicpage.ts';
import { classes } from '../util.ts';
import { IconPicker } from './iconpicker.tsx';
import { iconSaid, PageIconDrawn } from './pageicon.tsx';

/** How large the icon is drawn at the head of its page. */
const HEAD_SIZE = 52;

/**
 * `beside` is what else is offered beside Add icon where the head is pointed at (Add cover, `topiccover.tsx`);
 * `covered`, that the page has a cover, whose foot its icon overlaps.
 */
export function TopicHeadIcon({
  topic,
  mayChange,
  onSet,
  beside,
  covered = false,
}: {
  topic: TopicWhole;
  mayChange: boolean;
  onSet: (icon: string | null) => Promise<unknown>;
  beside?: ComponentChildren;
  covered?: boolean;
}) {
  const [picking, setPicking] = useState(false);
  const opener = useRef<HTMLButtonElement>(null);
  const icon = pageIconOf(topic.icon);
  const own = icon.kind !== 'page';
  if (!own && !mayChange) return null;
  const close = () => {
    setPicking(false);
    opener.current?.focus({ preventScroll: true });
  };
  const choose = (chosen: string | null) => {
    close();
    void onSet(chosen);
  };
  return (
    <div class={classes('topic-icon-row', own && 'has-icon', covered && 'is-covered')}>
      {own && !mayChange && (
        <span class="topic-icon" role="img" aria-label={`Icon: ${iconSaid(icon)}`}>
          <PageIconDrawn icon={icon} size={HEAD_SIZE} />
        </span>
      )}
      {own && mayChange && (
        <button ref={opener} type="button" class="ghost topic-icon" aria-label={`Change icon (${iconSaid(icon)})`} title="Change icon" aria-expanded={picking} onClick={() => setPicking(!picking)}>
          <PageIconDrawn icon={icon} size={HEAD_SIZE} />
        </button>
      )}
      {!own && (
        <button ref={opener} type="button" class="ghost topic-add-icon" aria-expanded={picking} onClick={() => setPicking(!picking)}>
          <PageIconDrawn icon={icon} size={14} />
          Add icon
        </button>
      )}
      {beside}
      {picking && (
        <IconPicker
          opener={opener}
          called={topic.title}
          chosen={topic.icon}
          emoji
          removeSays="Remove the icon: the page is drawn as a plain page"
          onChoose={choose}
          onClose={close}
        />
      )}
    </div>
  );
}
