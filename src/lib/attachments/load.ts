import { createQuery, queryOptions } from '@tanstack/svelte-query';
import { type Attachment, commands } from '../ipc/bindings';
import { unwrap } from '../ipc/unwrap';

/** What owns an Attachment: a Task's Comment, a Journal Entry, or a Task's notes (the Task's id). */
export type OwnerKind = 'comment' | 'entry' | 'task_notes';

/**
 * The query key of one owner's files. It sits under the owner Module's own key (`todo`, `journal`),
 * so the invalidation that follows every change and every sync event reloads the files too.
 */
export const attachmentsKey = (kind: OwnerKind, id: string) =>
  kind === 'entry'
    ? (['journal', 'attachments', id] as const)
    : (['todo', 'attachments', kind, id] as const);

const batches = new Map<
  OwnerKind,
  { ids: Set<string>; rows: Promise<Map<string, Attachment[]>> }
>();

/**
 * One owner's files. Owners that ask in the same moment (every Entry of a Page, every Comment of
 * a Task) share one `attachment_list` call; each gets its own part of the answer.
 */
export function loadOwnerAttachments(kind: OwnerKind, id: string): Promise<Attachment[]> {
  let batch = batches.get(kind);
  if (!batch) {
    const ids = new Set<string>();
    const rows = (async () => {
      await new Promise((resolve) => setTimeout(resolve, 0));
      batches.delete(kind);
      const grouped = new Map<string, Attachment[]>();
      for (const row of await unwrap(commands.attachmentList(kind, [...ids]))) {
        grouped.set(row.owner_id, [...(grouped.get(row.owner_id) ?? []), row]);
      }
      return grouped;
    })();
    batch = { ids, rows };
    batches.set(kind, batch);
  }
  batch.ids.add(id);
  return batch.rows.then((grouped) => grouped.get(id) ?? []);
}

export const attachmentsQuery = (kind: OwnerKind, id: string) =>
  queryOptions({
    queryKey: attachmentsKey(kind, id),
    queryFn: () => loadOwnerAttachments(kind, id),
  });

/** The live files of one owner (`id` null: none, nothing is asked). */
export function useOwnerAttachments(owner: () => { kind: OwnerKind; id: string | null }) {
  return createQuery(() => {
    const { kind, id } = owner();
    return { ...attachmentsQuery(kind, id ?? ''), enabled: id !== null };
  });
}
