// How a topic's page is drawn where a site of its project shows it
// (`pagesettings.ts`), kept with the topic as fields of its row: a group of
// its drawer's Details, under its properties (the owner folded the Page tab
// that held it into Details), rows of the one list Details is. The same rows
// are This page in its Design panel (card 1221, `designpanel.tsx`), the Web
// page switch first in both: the page's own, saved as each is changed, live
// for everyone who reads it (no Save for everyone, spec 1246 q6). What it offers is its project's design
// library's, never a list of its own: the templates are its components
// with a slot, the widths its dimension tokens under `width`, the colours
// its colour tokens, and the parts a template is coloured by are the
// template's own top and the frames directly in it. A route of the site
// that says its own template is drawn in that one all the same.

import { useEffect, useState } from 'preact/hooks';
import { BACKGROUNDS, backgroundsWritten, FULL, HERO, HERO_NAMES, HEROES, offersOf, partsOf, SCHEME, TEMPLATE, TEXT, TYPEFACE, WEB, WIDTH } from '../pagesettings.ts';
import type { Hero } from '../pagesettings.ts';
import type { TopicWhole } from '../topicpage.ts';
import { useDesign } from './layoutblocks.tsx';

/** One setting: its label, and its choice. */
function Choice({ id, label, value, options, disabled, onChoose }: { id: string; label: string; value: string; options: [string, string][]; disabled?: boolean; onChoose: (value: string) => void }) {
  return (
    <>
      <dt title={label}>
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

/** The Web page switch (card 1221): drawn as a web page in its template and tokens, or a plain document; the page's own. */
export function WebSwitch({ on, mayChange, onSwitch }: { on: boolean; mayChange: boolean; onSwitch: (on: boolean) => void }) {
  return (
    <label class="discussion-switch web-switch" title={on ? 'Drawn as a web page, in its template and its tokens, for everyone' : 'Switch it on to draw it as a web page, for everyone'}>
      <input type="checkbox" role="switch" class="switch" aria-label="Web page" checked={on} disabled={!mayChange} onChange={(event) => onSwitch(event.currentTarget.checked)} />
      <span>{on ? 'On: drawn as a web page' : 'Off: a plain document'}</span>
    </label>
  );
}

type Setter = (fields: Record<string, unknown>) => Promise<boolean>;

/** A topic's page settings, chosen by whoever may change it and said to anybody else: the Page group of Details. */
export function PageGroup({ topic, mayChange, set }: { topic: TopicWhole; mayChange: boolean; set: Setter }) {
  const project = topic.project;
  const design = useDesign(project);
  return (
    <section class="details-group topic-page-settings" aria-label="Page">
      <h3 class="details-group-head">Page</h3>
      <p class="faint topic-page-said">How it is drawn where a site of {project ? 'its project' : 'a project'} shows it.</p>
      {project && design === null && <p class="faint">Reading the design library</p>}
      {!project && <p class="faint">It is of no project, so its template, width and colours are the site's that shows it.</p>}
      <PageRows topic={topic} mayChange={mayChange} set={set} />
      {topic.cover === null && <p class="faint topic-page-said">It has no cover yet: Add cover, by its title, gives it one.</p>}
    </section>
  );
}

/** A token as a choice calls it: its last word, as the panel's block chosen names one (`scheme.dark` is Dark). */
const called = (path: string): string => {
  const last = path.split('.').at(-1) ?? path;
  return last.charAt(0).toUpperCase() + last.slice(1).replaceAll('-', ' ');
};

/** The rows of a page's settings, the Web page switch first: in Details' Page group and the Design panel's This page. */
export function PageRows({ topic, mayChange, set, place = 'details' }: { topic: TopicWhole; mayChange: boolean; set: Setter; place?: string }) {
  const project = topic.project;
  const design = useDesign(project);
  const settings = topic.page;
  // What was chosen, drawn at once while the topic is written and read again.
  const [backgrounds, setBackgrounds] = useState(settings.backgrounds);
  useEffect(() => setBackgrounds(settings.backgrounds), [backgroundsWritten(settings.backgrounds)]);
  const [web, setWeb] = useState(settings.web);
  useEffect(() => setWeb(settings.web), [settings.web]);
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
  // Ids of their own where the panel draws the same rows beside Details.
  const id = (what: string) => (place === 'details' ? `topic-page-${what}-${topic.id}` : `topic-page-${place}-${what}-${topic.id}`);
  const keep = (value: string | null, options: [string, string][]) => (value && !options.some(([one]) => one === value) ? [...options, [value, `${value} (not in the library)`] as [string, string]] : options);
  const templateOptions = keep(settings.template, [['', 'None: the route says'], ...offers.templates.map((one): [string, string] => [one.name, one.title])]);
  const widthOptions = keep(settings.width, [['', "The template's"], ...offers.widths.map((one): [string, string] => [one.path, `${one.path.slice('width.'.length)} (${one.value})`]), [FULL, 'The whole width']]);
  const heroOptions: [string, string][] = HEROES.map((one: Hero) => [one, HERO_NAMES[one]]);
  const colourOptions: [string, string][] = [['', "The template's"], ...offers.colours.map((one): [string, string] => [one, one])];
  // Its own scheme, typeface and text size (card 1221), each of the library's tokens; nothing is the site's own.
  const schemeOptions = keep(settings.scheme, [['', "The site's"], ...offers.schemes.map((one): [string, string] => [one, called(one)])]);
  const typefaceOptions = keep(settings.typeface, [['', "The site's"], ...offers.typefaces.map((one): [string, string] => [one, called(one)])]);
  const textOptions = keep(settings.text, [['', "The site's"], ...offers.texts.map((one): [string, string] => [one, called(one)])]);
  return (
      <dl class="topic-details-list">
        <dt title="Web page">Web page</dt>
        <dd class="topic-details-web">
          <WebSwitch
            on={web}
            mayChange={mayChange}
            onSwitch={(on) => {
              setWeb(on);
              void set({ [WEB]: on });
            }}
          />
        </dd>
        <Choice id={id('template')} label="Template" value={settings.template ?? ''} options={templateOptions} disabled={!mayChange} onChoose={choose(TEMPLATE)} />
        <Choice id={id('width')} label="Width" value={settings.width ?? ''} options={widthOptions} disabled={!mayChange} onChoose={choose(WIDTH)} />
        <Choice id={id('hero')} label="Cover" value={settings.hero ?? 'band'} options={heroOptions} disabled={!mayChange} onChoose={choose(HERO)} />
        {/* A colour for each part of its template, labelled by the part; none until a template is chosen. */}
        {parts.length === 0 ? (
          <>
            <dt title="Colours">Colours</dt>
            <dd class="faint">Choose a template to colour its parts.</dd>
          </>
        ) : (
          parts.map((part) => (
            <Choice key={part.id} id={id(`colour-${part.id}`)} label={`${part.name} colour`} value={backgrounds.find(([one]) => one === part.id)?.[1] ?? ''} options={keep(backgrounds.find(([one]) => one === part.id)?.[1] ?? null, colourOptions)} disabled={!mayChange} onChoose={colour(part.id)} />
          ))
        )}
        <Choice id={id('scheme')} label="Scheme" value={settings.scheme ?? ''} options={schemeOptions} disabled={!mayChange} onChoose={choose(SCHEME)} />
        <Choice id={id('typeface')} label="Typeface" value={settings.typeface ?? ''} options={typefaceOptions} disabled={!mayChange} onChoose={choose(TYPEFACE)} />
        <Choice id={id('text')} label="Text" value={settings.text ?? ''} options={textOptions} disabled={!mayChange} onChoose={choose(TEXT)} />
      </dl>
  );
}
