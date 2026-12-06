// What is said under a secret's name as it is set (card 941; the owner, 2026-12-04, typing RIOT_API_KEY as the name of
// BigLeagues' Riot key and refused): a name that would be refused is offered as what it may be called, a button that
// puts it in the box; and the variable a program reads is said to be chosen where the secret is handed, not here.

import { secretNameFor } from '../projectenvs.ts';

export function SecretNameSaid({ name, onUse }: { name: string; onUse: (name: string) => void }) {
  const better = secretNameFor(name);
  // What a program reads it as is said in the words typed, where they are a variable's (`RIOT_API_KEY`).
  const typed = name.trim();
  const variable = /^[A-Za-z_][A-Za-z0-9_]*$/.test(typed) && typed !== typed.toLowerCase() ? typed : 'STRIPE_KEY';
  return (
    <>
      {better && (
        <span class="row secret-better">
          <span class="grow">A secret's name is lowercase letters, digits, <code>-</code>, <code>_</code> and <code>.</code>.</span>
          <button type="button" onClick={() => onUse(better)}>
            Use {better}
          </button>
        </span>
      )}
      <span class="faint secret-variable">
        The variable a program reads, as <code>{variable}</code>, is chosen where the secret is handed: <code>{variable}={better ?? (typed || 'stripe')}</code>.
      </span>
    </>
  );
}
