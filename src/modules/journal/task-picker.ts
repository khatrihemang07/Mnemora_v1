/** The keys of the "Comment on a task" picker's list: where the highlight goes, or pick or close. */
export type PickerAction = { index: number } | 'pick' | 'close';

/** What a key does in the picker, given the highlighted row and how many rows there are; null leaves the key alone. */
export function stepPicker(index: number, key: string, count: number): PickerAction | null {
  switch (key) {
    case 'ArrowDown':
      return { index: Math.min(index + 1, Math.max(count - 1, 0)) };
    case 'ArrowUp':
      return { index: Math.max(index - 1, 0) };
    case 'Enter':
      return count > 0 ? 'pick' : null;
    case 'Escape':
      return 'close';
    default:
      return null;
  }
}

/** What the picker shows in place of rows, if anything. */
export type PickerStatus = 'loading' | 'failed' | 'no-match' | 'empty' | 'rows';

/** The picker's state for the list: loading, failed, nothing open, nothing matching, or rows to show. */
export function pickerStatus(state: {
  loading: boolean;
  failed: boolean;
  query: string;
  rows: number;
}): PickerStatus {
  if (state.failed) return 'failed';
  if (state.loading) return 'loading';
  if (state.rows > 0) return 'rows';
  return state.query.trim() ? 'no-match' : 'empty';
}
