/** What the Journal says over its lines when Task comments cannot load. */
export const COMMENTS_FAILED = "Task comments couldn't load.";

/**
 * The notice for a failed comments load, while a Module offers comments (`on`). Null otherwise: the
 * Journal lines show regardless, and nothing shows while no Module offers comments.
 */
export function commentsNotice(on: boolean, state: { isError: boolean }): string | null {
  return on && state.isError ? COMMENTS_FAILED : null;
}
