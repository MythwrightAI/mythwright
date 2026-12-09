// Words that may be broken over lines only between their parts (card 1194: a project's Telemetry stood an address's
// `.../v1/trace` over a lone `s`, its box set to break anywhere): an address after its slashes, an exporter's line after
// its `=` and its `%20` too (`breakParts`). Each part is drawn whole (`.telemetry-word`, no wrapping inside), with a place
// to break between it and the next, so a part wider than its box scrolls within the box rather than breaking. A key is
// no word, and is seen whole rather than scrolled: it alone breaks anywhere (`loose`, `.telemetry-loose`), as the key's
// own box does.

import { Fragment } from 'preact';
import { breakParts } from '../telemetry.ts';

/** Words broken over lines only between their parts, each part whole but `loose`, which may break anywhere. */
export function Broken({ text, loose }: { text: string; loose?: string }) {
  return (
    <>
      {breakParts(text).map((part, at) => (
        <Fragment key={at}>
          {at > 0 && <wbr />}
          <span class={part === loose ? 'telemetry-loose' : 'telemetry-word'}>{part}</span>
        </Fragment>
      ))}
    </>
  );
}

/** Lines, each broken only between its parts, apart from the next as the text copied says it; `loose` as `Broken` has it. */
export function BrokenLines({ lines, loose }: { lines: string[]; loose?: string }) {
  return (
    <>
      {lines.map((line, at) => (
        <Fragment key={at}>
          {at > 0 && '\n'}
          <Broken text={line} loose={loose} />
        </Fragment>
      ))}
    </>
  );
}
