// What draws one block of somebody's words as something other than its text
// (a diagram, a table, a box), held apart from the rest of the page: one
// that throws, as it is first drawn or any time after, is its text with one
// quiet line under it saying it was not drawn and why, and nothing else on
// the page is taken with it.
//
// Without it a throw in one drawing took everything round it: in the block
// editor (`write/drawn.ts`) the editor drew nothing of the page as it was
// opened, and kept what it showed from then on as it was changed; on a page
// read, the article stopped at the block that threw.

import { Component } from 'preact';
import type { ComponentChildren } from 'preact';
import { notDrawnSaid } from '../diagrams.ts';
import { CodeBox } from './codeblock.tsx';

interface Props {
  /** The block's text, shown where its drawing threw; nothing where it is in sight already (the editor's, being written). */
  text: string | null;
  /** What the block is written in, said on what is shown in its place (`data-lang`). */
  lang: string;
  children: ComponentChildren;
}

/** A drawing of a block that, where it throws, is the block's text and one line saying why it was not drawn. */
export class HeldApart extends Component<Props, { failed: string | null }> {
  override state = { failed: null as string | null };

  static getDerivedStateFromError(err: unknown): { failed: string } {
    return { failed: notDrawnSaid(err) };
  }

  override componentDidCatch(err: unknown): void {
    // Said for whoever looks into why: the page itself says only the one line.
    console.warn('a block could not be drawn', err);
  }

  override render() {
    const { failed } = this.state;
    return failed === null ? this.props.children : <Undrawn text={this.props.text} lang={this.props.lang} said={failed} />;
  }
}

/** A block shown in place of its drawing: its text, where it is not in sight already, and the line saying why. */
export function Undrawn({ text, lang, said }: { text: string | null; lang: string; said: string }) {
  return (
    <div class="code-undrawn" data-lang={lang}>
      {text !== null && <CodeBox text={text} />}
      <p class="faint code-undrawn-said">{said}</p>
    </div>
  );
}
