// What an agent's program offers as its own approval modes (card 918): enforced by the program, not the factory,
// and said in its words. Apart from `api.ts`, which is at its ceiling.

/** One approval mode of an agent's program, as its package says it, with the factory's word it stands for (`is`). */
export interface ProgramMode {
  name: string;
  is: string;
  says: string;
  default: boolean;
}
