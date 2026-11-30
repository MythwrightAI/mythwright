// The routes of a view's visibility and of the reader's own changes to it
// (`drafts.ts`), beside the rest of the API (`api.ts`, which is as long as
// a file may be).

import { call } from './api.ts';
import type { Collection } from './api.ts';
import type { Carried, Saved } from './table.ts';

const id = encodeURIComponent;
const at = (project: string, collection: string, view: string) => `/collections/${id(project)}/${id(collection)}/views/${id(view)}`;

/** The reader's own changes to a view: kept, forgotten (`null`), or saved for everybody (`'save'`). The table as they then have it. */
export function drafted(project: string, collection: string, view: string, draft: (Saved & Partial<Carried>) | null | 'save'): Promise<Collection> {
  if (draft === 'save') return call<Collection>('POST', `${at(project, collection, view)}/draft/save`);
  return draft ? call<Collection>('PUT', `${at(project, collection, view)}/draft`, draft) : call<Collection>('DELETE', `${at(project, collection, view)}/draft`);
}

/** Shares the reader's own private view with everybody who may read the table. */
export function shareView(project: string, collection: string, view: string): Promise<Collection> {
  return call<Collection>('POST', `${at(project, collection, view)}/share`);
}
