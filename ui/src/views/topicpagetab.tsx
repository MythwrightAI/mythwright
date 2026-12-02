// The Page tab of a topic's drawer, beside Details: how its page is drawn
// where a site of its project shows it (`pagesettings.ts`), kept with the
// topic as fields of its row. What it offers is its project's design
// library's, never a list of its own: the templates are its components
// with a slot, the widths its dimension tokens under `width`, the colours
// its colour tokens, and the parts a template is coloured by are the
// template's own top and the frames directly in it. A route of the site
// that says its own template is drawn in that one all the same.

import { useEffect, useState } from 'preact/hooks';
import { BACKGROUNDS, backgroundsWritten, FULL, HERO, HERO_NAMES, HEROES, offersOf, partsOf, TEMPLATE, WIDTH } from '../pagesettings.ts';
import type { Hero } from '../pagesettings.ts';
import type { TopicWhole } from '../topicpage.ts';
import { useDesign } from './layoutblocks.tsx';

/** One setting: its label, and its choice. */
function Choice({ id, label, value, options, disabled, onChoose }: { id: string; label: string; value: string; options: [string, string][]; disabled?: boolean; onChoose: (value: string) => void }) {
  return (
    <>
      <dt>
        <label for={id}>{label}</label>
      </dt>
      <dd>
        <select id={id} value={value} disabled={disabled} onChange={(event) => onChoose((event.target as HTMLSelectElement).value)}>
          {options.map(([one, said]) => (
            <option key={one} value={one}>
              {said}
            </option>
          ))}
        </select>
      </dd>
    </>
  );
}

/** A topic's page settings, chosen by whoever may change it and said to anybody else. */
export function PageTab({ topic, mayChange, set }: { topic: TopicWhole; mayChange: boolean; set: (fields: Record<string, unknown>) => Promise<boolean> }) {
  const project = topic.project;
  const design = useDesign(project);
  const settings = topic.page;
  // What was chosen, drawn at once while the topic is written and read again.
  const [backgrounds, setBackgrounds] = useState(settings.backgrounds);
  useEffect(() => setBackgrounds(settings.backgrounds), [backgroundsWritten(settings.backgrounds)]);
  const templates = (design?.components ?? []).filter((one) => one.slotted).map((one) => ({ name: one.name, title: one.title }));
  const offers = offersOf(design?.library.tokens ?? null, templates);
  const chosen = design?.components.find((one) => one.name === settings.template) ?? null;
  const parts = chosen ? partsOf(chosen.root) : [];
  const choose = (field: string) => (value: string) => void set({ [field]: value });
  const colour = (part: string) => (value: string) => {
    const now = backgrounds.filter(([one]) => one !== part);
    const next: [string, string][] = value ? [...now, [part, value]] : now;
    setBackgrounds(next);
    void set({ [BACKGROUNDS]: backgroundsWritten(next) });
  };
  const id = (what: string) => `topic-page-${what}-${topic.id}`;
  const keep = (value: string | null, options: [string, string][]) => (value && !options.some(([one]) => one === value) ? [...options, [value, `${value} (not in the library)`] as [string, string]] : options);
  const templateOptions = keep(settings.template, [['', 'None: the route says'], ...offers.templates.map((one): [string, string] => [one.name, one.title])]);
  const widthOptions = keep(settings.width, [['', "The template's"], ...offers.widths.map((one): [string, string] => [one.path, `${one.path.slice('width.'.length)} (${one.value})`]), [FULL, 'The whole width']]);
  const heroOptions: [string, string][] = HEROES.map((one: Hero) => [one, HERO_NAMES[one]]);
  const colourOptions: [string, string][] = [['', "The template's"], ...offers.colours.map((one): [string, string] => [one, one])];
  return (
    <div class="topic-details topic-page-settings" role="tabpanel" id={`topic-page-${topic.id}`} aria-labelledby={`topic-pane-page-${topic.id}`}>
      <p class="faint topic-page-said">How this page is drawn where a site of {project ? 'its project' : 'a project'} shows it. A route of the site that names its own template is drawn in that one.</p>
      {project && design === null && <p class="faint">Reading the design library</p>}
      {!project && <p class="faint">This page is of no project, so nothing here offers a design library: its template, width and colours are said by the site that shows it.</p>}
      <dl class="topic-details-list">
        <Choice id={id('template')} label="Template" value={settings.template ?? ''} options={templateOptions} disabled={!mayChange} onChoose={choose(TEMPLATE)} />
        <Choice id={id('width')} label="Width" value={settings.width ?? ''} options={widthOptions} disabled={!mayChange} onChoose={choose(WIDTH)} />
        <Choice id={id('hero')} label="Cover" value={settings.hero ?? 'band'} options={heroOptions} disabled={!mayChange} onChoose={choose(HERO)} />
      </dl>
      {topic.cover === null && <p class="faint topic-page-said">It has no cover yet: Add cover, by its title, gives it one.</p>}
      <h3 class="topic-page-label">Colours</h3>
      {parts.length === 0 ? (
        <p class="faint topic-page-said">Choose a template to colour its parts.</p>
      ) : (
        <dl class="topic-details-list topic-page-colours">
          {parts.map((part) => (
            <Choice key={part.id} id={id(`colour-${part.id}`)} label={part.name} value={backgrounds.find(([one]) => one === part.id)?.[1] ?? ''} options={keep(backgrounds.find(([one]) => one === part.id)?.[1] ?? null, colourOptions)} disabled={!mayChange} onChoose={colour(part.id)} />
          ))}
        </dl>
      )}
    </div>
  );
}
