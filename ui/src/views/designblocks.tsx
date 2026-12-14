// The Design panel's *Blocks* (card 1221, the page builder's P5): what the
// page's `/` menu offers (the project's `design/blocks.json`, or what ships:
// `layoutoffered.ts`) and every component of its design library, each put on
// the page by a press: after the block chosen where one is, else where the
// caret is, as one change of the page made in its editor
// (`write/blockkeyed.ts`), live for everyone.

import { chosenBlock } from '../chosenblock.ts';
import type { TopicWhole } from '../topicpage.ts';
import { askBlockPut } from '../write/blockasked.ts';
import { offeredFor, useDesign } from './layoutblocks.tsx';

/** One thing the panel puts on the page: what it is called, what it says, and its text. */
interface Put {
  title: string;
  says: string;
  text: string;
  component?: string;
}

/** The blocks and the components of a page's project, as the panel offers them. */
export function DesignBlocks({ topic, mayChange, onSaid }: { topic: TopicWhole; mayChange: boolean; onSaid: (said: string) => void }) {
  const design = useDesign(topic.project);
  const chosen = chosenBlock.value?.page === topic.id ? chosenBlock.value.id : null;
  const offered: Put[] = offeredFor(topic.project).map((one) => ({ title: one.title, says: one.says, text: one.text }));
  const components: Put[] = (design?.components ?? []).map((one) => ({ title: one.title, says: `The library's ${one.name}`, text: `\`\`\`component\nname: ${one.name}\n\`\`\``, component: one.name }));
  const put = (one: Put) => onSaid(askBlockPut(topic.id, one.text, chosen) ? 'Saved, live for everyone' : 'Not saved: open the page to change it');
  const list = (title: string, all: Put[]) =>
    all.length > 0 && (
      <div class="design-blocks" role="group" aria-label={title}>
        <p class="faint design-note">{title}</p>
        {all.map((one) => (
          <button type="button" key={`${title}:${one.title}`} class="design-block-put" disabled={!mayChange} title={one.says} data-put={one.component ?? one.title} onClick={() => put(one)}>
            <span>{one.title}</span>
            <span class="faint">{one.says}</span>
          </button>
        ))}
      </div>
    );
  return (
    <>
      <p class="faint design-note">{chosen ? `Put after the block chosen, ${chosen}.` : 'Put where the caret is.'}</p>
      {list('Blocks', offered)}
      {list('Components', components)}
      {topic.project && design && components.length === 0 && <p class="faint design-note">The design library has no component to put on a page.</p>}
      {!topic.project && <p class="faint design-note">A page of no project is offered no components: they are a project's design library's.</p>}
    </>
  );
}
