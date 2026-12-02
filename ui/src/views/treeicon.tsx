// A page's icon in the Topics panel's tree, for whoever may change the
// page: a button of its own beside the page's name, which opens the
// picker the page's head opens (`IconPicker`, with Emoji and Icons, a box
// to find one in, the theme's colours and Remove), put under the icon.
// Pressing the name still opens the page and pressing the fold's box
// still folds it: the icon is neither, and a carry of the line begins
// only on its name (`treedrag.tsx`), so pressing the icon never carries
// it. For whoever may not change it the icon is drawn in the name's
// button and is part of it (`wikitree.tsx`).
//
// A choice is a change of the topic's `icon` field, through the door any
// record is changed by, as the page's head makes it.

import { useRef, useState } from 'preact/hooks';
import { api } from '../api.ts';
import { pageIconOf } from '../pageicon.ts';
import { attempt } from '../store.ts';
import type { TopicLine } from '../topicpage.ts';
import { readTopics } from '../topicsread.ts';
import { IconPicker } from './iconpicker.tsx';
import { FieldIcon, iconSaid } from './pageicon.tsx';

export function TreeIcon({ line }: { line: TopicLine }) {
  const [picking, setPicking] = useState(false);
  const opener = useRef<HTMLButtonElement>(null);
  const close = () => {
    setPicking(false);
    opener.current?.focus({ preventScroll: true });
  };
  const choose = (chosen: string | null) => {
    close();
    void attempt(() => api.setRecord(line.id, { icon: chosen })).then(() => readTopics());
  };
  const icon = pageIconOf(line.icon);
  return (
    <>
      <button
        ref={opener}
        type="button"
        class="ghost wiki-icon"
        aria-label={`Change the icon of ${line.title}`}
        title={icon.kind === 'page' ? 'Add an icon' : `Change the icon (${iconSaid(icon)})`}
        aria-expanded={picking}
        data-untipped
        onClick={() => setPicking(!picking)}
      >
        <FieldIcon said={line.icon} size={14} />
      </button>
      {picking && (
        <IconPicker
          opener={opener}
          called={line.title}
          chosen={line.icon}
          emoji
          removeSays="Remove the icon: the page is drawn as a plain page"
          onChoose={choose}
          onClose={close}
        />
      )}
    </>
  );
}
