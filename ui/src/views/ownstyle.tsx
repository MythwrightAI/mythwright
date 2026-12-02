// Settings › Appearance: the factory's own stylesheet, a line of its own.
// Where there is one it says so, with the file (opened in its project) and
// the switch that leaves it out of every page, which only whoever manages
// the factory may press; where there is none it says where one would go.
// A window opened with `?nocss` says that it leaves it out. What it is,
// and what reads and follows it, is `ownstylekept.ts`.

import { attempt, openTab } from '../store.ts';
import { leftOutHere, styled, switchesStyle, switchStyle } from '../ownstylekept.ts';

export function OwnStyleLine() {
  const stands = styled.value;
  if (!stands?.project) return null;
  const { project, path, there, on } = stands;
  const file = (
    <button type="button" class="ghost link own-style-path" onClick={() => openTab({ kind: 'file', project, path })}>
      <code>{path}</code>
    </button>
  );
  return (
    <div class="appearance-line own-style" data-there={there} data-on={on}>
      <span class="appearance-label" id="appearance-own-style">
        Custom CSS
      </span>
      {there ? (
        <>
          <span class="own-style-says">{on ? 'A custom stylesheet is in use, worn by every page:' : 'A custom stylesheet is switched off, worn by no page:'}</span>
          {file}
          <div class="pills" role="radiogroup" aria-labelledby="appearance-own-style">
            {([true, false] as const).map((one) => (
              <button key={String(one)} type="button" role="radio" aria-checked={on === one} disabled={!switchesStyle()} onClick={() => void attempt(() => switchStyle(one))}>
                {one ? 'On' : 'Off'}
              </button>
            ))}
          </div>
          {leftOutHere && <span class="faint">This window leaves it out (<code>?nocss</code>).</span>}
        </>
      ) : (
        <span class="faint">
          None. A stylesheet saved as {file} is worn by every page after the client’s own styles, taken up as it is saved.
        </span>
      )}
    </div>
  );
}
