// The factory's own emoji as they are drawn (card 1253, `ownemoji.ts`): one
// as its picture at the size of the words around it, an emoji however it
// is written (as itself, or as one of the factory's own by name), and the
// small form the emoji picker opens to add one: a picture chosen, pasted
// or dropped, a name, how it will look, and Add.

import type { ComponentChildren } from 'preact';
import { useEffect, useMemo, useRef, useState } from 'preact/hooks';
import { addOwnEmoji, nameOfFile, nameWrong, ownMay, ownNamed, ownParts, ownPicture, PICTURES } from '../ownemoji.ts';
import type { Own } from '../ownemoji.ts';
import { attempt } from '../store.ts';
import { classes } from '../util.ts';

/** One of the factory's own, as its picture: read out, and said where it is pointed at, as it is written. */
export function OwnEmoji({ own, written }: { own: Pick<Own, 'name' | 'at'>; written?: string }) {
  const said = written ?? `:${own.name}:`;
  return <img class="own-emoji" src={ownPicture(own)} alt={said} title={said} draggable={false} data-own={own.name} />;
}

/** Words with each of the factory's own written by its name drawn as its picture, and the rest drawn by `rest`. */
export function withOwnEmoji(text: string, rest: (words: string) => ComponentChildren[]): ComponentChildren[] {
  return ownParts(text).flatMap((part) => (typeof part === 'string' ? rest(part) : [<OwnEmoji own={part.own} written={part.written} />]));
}

/** An emoji as it is written: one of the factory's own by name as its picture while it has it and the reader sees it, else as the words. */
export function EmojiShown({ emoji }: { emoji: string }) {
  const own = /^:[a-z0-9_-]{2,32}:$/.test(emoji) ? ownNamed(emoji) : null;
  return own ? <OwnEmoji own={own} written={emoji} /> : <>{emoji}</>;
}

/** The kinds a picture may be, as a person reads them. */
const KINDS_SAID = 'a PNG, GIF, WebP or SVG';

/** The form that adds one: `onAdded` is handed it once the daemon has it, `onCancel` goes back without. */
export function AddEmoji({ onAdded, onCancel }: { onAdded: (one: Own) => void; onCancel: () => void }) {
  const [file, setFile] = useState<File | null>(null);
  const [name, setName] = useState('');
  // A name typed by hand is not made again from the next picture chosen.
  const [typed, setTyped] = useState(false);
  const [said, setSaid] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [over, setOver] = useState(false);
  const chooser = useRef<HTMLInputElement>(null);
  const preview = useMemo(() => (file ? URL.createObjectURL(file) : null), [file]);
  useEffect(() => () => void (preview && URL.revokeObjectURL(preview)), [preview]);
  const most = ownMay.value.most;
  const wrong = nameWrong(name);

  const take = (one: File | null | undefined) => {
    if (!one) return;
    if (!PICTURES.split(',').includes(one.type)) return setSaid(`${one.name || 'That'} is not ${KINDS_SAID}.`);
    if (one.size > most) return setSaid(`${one.name || 'That picture'} is ${Math.ceil(one.size / 1024)} KB; an emoji is ${most / 1024} KB at most.`);
    setFile(one);
    setSaid(null);
    if (!typed && one.name && !/^image\.[a-z]+$/i.test(one.name)) setName(nameOfFile(one.name));
  };
  const add = async (event: Event) => {
    event.preventDefault();
    if (!file || wrong || busy) return;
    setBusy(true);
    const added = await attempt(() => addOwnEmoji(name, file));
    setBusy(false);
    if (added) onAdded(added);
  };

  return (
    <form
      class={classes('ownemoji-add', over && 'over')}
      aria-label="Add emoji"
      onSubmit={add}
      onPaste={(event) => {
        const pasted = event.clipboardData?.files?.[0];
        if (pasted) {
          event.preventDefault();
          take(pasted);
        }
      }}
      onDragOver={(event) => {
        event.preventDefault();
        setOver(true);
      }}
      onDragLeave={() => setOver(false)}
      onDrop={(event) => {
        event.preventDefault();
        setOver(false);
        take(event.dataTransfer?.files?.[0]);
      }}
    >
      <strong class="ownemoji-title">Add emoji</strong>
      <button type="button" class="ownemoji-picture" onClick={() => chooser.current?.click()} aria-label={file ? 'Choose another picture' : 'Choose a picture'}>
        {preview ? <img src={preview} alt="" /> : <span class="faint">Choose a picture, or paste or drop one here</span>}
      </button>
      <input ref={chooser} class="ownemoji-file" type="file" accept={PICTURES} tabIndex={-1} aria-hidden="true" onChange={(event) => take(event.currentTarget.files?.[0])} />
      <label class="ownemoji-name">
        <span>Name</span>
        <input
          type="text"
          value={name}
          placeholder="shipit"
          autocomplete="off"
          spellcheck={false}
          aria-invalid={!!name && !!wrong}
          onInput={(event) => {
            setTyped(true);
            setName(event.currentTarget.value.toLowerCase().replace(/\s+/g, '-'));
          }}
        />
      </label>
      <p class="ownemoji-looks faint" aria-live="polite">
        {preview && name && !wrong ? (
          <>
            Looks like <img class="own-emoji" src={preview} alt={`:${name}:`} /> where :{name}: is written
          </>
        ) : name && wrong ? (
          wrong
        ) : (
          `${KINDS_SAID}, ${most / 1024} KB at most; written as :name:`
        )}
      </p>
      {said && (
        <p class="ownemoji-said error-text" role="alert">
          {said}
        </p>
      )}
      <div class="ownemoji-acts">
        <button type="button" class="ghost" onClick={onCancel}>
          Cancel
        </button>
        <button type="submit" class="primary" disabled={!file || !!wrong || busy}>
          Add
        </button>
      </div>
    </form>
  );
}
