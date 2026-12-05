// An address of a resource opened in the client (card 865, G1): `/resource/<address>` (`table:shop/notes`,
// `record:shop/notes/shop-notes-3`) is asked of the daemon (`GET /api/resources/<address>`, the crate `resources`), which
// answers the client's path of the page that opens it (`open`), opened then as any address is. What is kept from whoever
// opens it is answered as nothing there, as an address of nothing is. `mw resource <address> --open` opens a browser at it.

/** Where in the client's paths an address of a resource is said. */
export const RESOURCE_PATH = '/resource/';

/** The address a client's path says, where it says one (`/resource/table:shop/notes`): nothing otherwise. */
export function addressIn(path: string): string | null {
  if (!path.startsWith(RESOURCE_PATH)) return null;
  const said = path.slice(RESOURCE_PATH.length).split('#')[0]!.split('?')[0]!;
  try {
    const address = decodeURIComponent(said);
    return /^[a-z]+:./.test(address) ? address : null;
  } catch {
    return null;
  }
}

/** The path of the route that resolves `address`: each part of it written whole, its `/`s kept as what parts it. */
export function routeOf(address: string): string {
  return `/resources/${address.split('/').map(encodeURIComponent).join('/')}`;
}
