// A document's properties asked for by the keyboard (card 840): they are at the top of Details in its page's tool
// window (`views/topicdrawer.tsx`), and the command `page.properties` (Alt, Shift and R) opens that at Details, or
// closes it where it is open there already. The command asks the page in front, which knows its drawer: a page with
// properties says so on its element (`data-props`), and hears the asking as an event of its own.

/** The command that opens a document's Details, where its properties are, or closes it. */
export const PROPERTIES_COMMAND = 'page.properties';

/** What a page with properties hears when they are asked for. */
export const PROPERTIES_ASKED = 'properties-asked';

/** The page with properties in the view `from` is in, or the one in front: what the command asks. */
function pageAsked(from: Element | null): Element | null {
  const view = from?.closest('.view') ?? document.querySelector('.view[data-focused="true"]');
  return (view ?? document).querySelector('.topic-page[data-props]');
}

/** Asks the page in front for its properties; whether there was one to ask. */
export function askProperties(from: Element | null): boolean {
  const page = pageAsked(from);
  page?.dispatchEvent(new CustomEvent(PROPERTIES_ASKED));
  return page !== null;
}

/** Whether a page in front has properties to ask for. */
export function propertiesOffered(): boolean {
  return pageAsked(null) !== null;
}
