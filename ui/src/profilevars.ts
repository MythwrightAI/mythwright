// What a person types as a variable of the factory's profile, as the value it is kept as (`views/profilevars.tsx`).

export type Plain = string | number | boolean;

/** What was typed as a variable's value: a number, true or false where it reads as one, and text otherwise. */
export function plainOf(typed: string): Plain {
  const said = typed.trim();
  if (said === 'true') return true;
  if (said === 'false') return false;
  if (said !== '' && Number.isFinite(Number(said))) return Number(said);
  return typed;
}
