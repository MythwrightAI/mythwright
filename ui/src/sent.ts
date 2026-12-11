// What the client says when the daemon refuses or does not answer, and the
// one request it sends again by itself.

/** A refusal from the daemon, in its own words. */
export class ApiError extends Error {
  status: number;
  kind: string;
  constructor(status: number, kind: string, message: string) {
    super(message);
    this.status = status;
    this.kind = kind;
  }
}

/**
 * What `send` brings back, where a read the browser dropped before any answer
 * came is sent once more. A browser drops every request in flight when the
 * system says the network changed, loopback included (`net::ERR_NETWORK_CHANGED`,
 * `client.md`): on this machine WSL does so now and then, and a page that had
 * just opened lost the read of a project's tree to it, which no one was left
 * to catch. A read sent again changes nothing and is answered. Nothing else is
 * sent again: the daemon may have done it before the answer was lost. A read
 * dropped twice, and anything else dropped once, is the daemon not answering.
 * One stopped by whoever sent it (an `AbortError`) is not sent again, and fails as it was stopped.
 */
export async function sentOnce(method: string, send: () => Promise<Response>): Promise<Response> {
  try {
    return await send();
  } catch (err) {
    if (stopped(err)) throw err;
    if (method === 'GET') {
      try {
        return await send();
      } catch {
        /* said below */
      }
    }
    throw new ApiError(0, 'unavailable', 'The daemon is not answering.');
  }
}

/** Whether `err` is a request stopped by whoever sent it. */
export function stopped(err: unknown): boolean {
  return err instanceof Error && err.name === 'AbortError';
}
