// The components of a project's Design page's Library (card 811): a grid
// of small pictures, each a component drawn with its props' defaults in
// the client's look and its name under it; one pressed opens it in place
// of the grid, with what it is for, its props, and every variant drawn in
// light and in dark, and a way back to them all.
//
// Everything is drawn by the one renderer (`designrender.ts`) in frames of
// their own that run nothing (no `allow-scripts`).

import { useEffect, useRef } from 'preact/hooks';
import type { Component } from '../designtree.ts';
import type { Library } from '../designrender.ts';
import { drawComponent, page, propLine, variantsPage } from '../designrender.ts';
import { prefersLight } from '../wearing.ts';
import { Empty } from '../ui.tsx';
import { COMPONENTS } from '../designlib.ts';
import { signs } from './signs.tsx';

/** What a component's picture is laid out by: in the middle of its tile, on the library's surface. */
const TILE = `html, body { height: 100%; } body { display: grid; place-items: center; padding: 12px; overflow: hidden; background: var(--color-surface, Canvas); color: var(--color-text, CanvasText); }`;

export function ComponentGrid(props: { names: string[]; read: Map<string, Component | { wrong: string }>; library: Library; open: string | null; onOpen: (name: string | null) => void }) {
  const { names, read, library, open } = props;
  const theme = prefersLight.value ? 'light' : 'dark';
  const shown = open ? read.get(open) : undefined;
  if (open && shown)
    return (
      <section class="design-components" aria-label="Components">
        <button type="button" class="ghost dc-back" onClick={() => props.onOpen(null)}>
          {signs.back(14)} Components
        </button>
        <ComponentCard name={open} read={shown} library={library} />
      </section>
    );
  return (
    <section class="design-components" aria-label="Components">
      <h3 class="dt-heading">Components</h3>
      {names.length === 0 && <Empty title="No components yet">{`Each is a file of ${COMPONENTS}, a tree of nodes with its props and variants.`}</Empty>}
      <div class="dc-grid">
        {names.map((name) => {
          const one = read.get(name)!;
          const title = 'wrong' in one ? name : (one.title ?? name);
          return (
            <button key={name} type="button" class="dc-tile" data-component={name} title={'wrong' in one ? one.wrong : (one.notes ?? title)} onClick={() => props.onOpen(name)}>
              <span class="dc-picture">
                {'wrong' in one ? (
                  <span class="dc-wrong">Does not check</span>
                ) : (
                  <iframe class="dc-drawn" title={`${title}, small`} sandbox="allow-same-origin" tabIndex={-1} srcdoc={page(library.tokens, drawComponent(one, {}, library), theme, TILE)} />
                )}
              </span>
              <span class="dc-name">{title}</span>
            </button>
          );
        })}
      </div>
    </section>
  );
}

/** One component: what it is called and said to be for, its props, and every variant of it in light and in dark. */
function ComponentCard({ name, read, library }: { name: string; read: Component | { wrong: string }; library: Library }) {
  if ('wrong' in read)
    return (
      <article class="design-component" data-component={name}>
        <h2>{name}</h2>
        <p class="design-wrong" role="alert">
          {read.wrong}
        </p>
      </article>
    );
  const title = read.title ?? name;
  return (
    <article class="design-component" data-component={name}>
      <div class="dc-head">
        <h2 class="grow">{title}</h2>
        <code class="faint">{name}</code>
      </div>
      <div class="design-about">
        {read.notes && <p>{read.notes}</p>}
        {read.props.length > 0 && (
          <ul class="design-props">
            {read.props.map((prop) => (
              <li key={prop.name}>
                <code>{propLine(prop)}</code>
              </li>
            ))}
          </ul>
        )}
      </div>
      <div class="design-frames">
        {(['light', 'dark'] as const).map((theme) => (
          <figure key={theme} class="design-frame">
            <figcaption>{theme === 'light' ? 'Light' : 'Dark'}</figcaption>
            <Drawn title={`${title} in ${theme}`} page={variantsPage(read, library, theme)} />
          </figure>
        ))}
      </div>
    </article>
  );
}

/**
 * A page drawn in a frame of its own that runs nothing (no `allow-scripts`),
 * as tall as what is in it: measured as it loads and as its width changes,
 * which the page beside it may do since nothing in the frame can.
 */
function Drawn({ title, page: drawn }: { title: string; page: string }) {
  const frame = useRef<HTMLIFrameElement>(null);
  const fit = () => {
    const shown = frame.current;
    const inside = shown?.contentDocument?.documentElement;
    if (shown && inside) shown.style.height = `${Math.ceil(inside.scrollHeight)}px`;
  };
  useEffect(() => {
    const shown = frame.current;
    if (!shown || typeof ResizeObserver === 'undefined') return;
    const watching = new ResizeObserver(fit);
    watching.observe(shown);
    return () => watching.disconnect();
  }, []);
  return <iframe ref={frame} class="design-drawn" title={title} sandbox="allow-same-origin" srcdoc={drawn} onLoad={fit} />;
}
