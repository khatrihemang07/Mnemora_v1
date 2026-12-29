import { describe, expect, it } from 'vitest';
import { pickerStatus, stepPicker } from './task-picker';

describe('stepPicker', () => {
  it('arrows move the highlight and stop at the ends of the list', () => {
    expect(stepPicker(0, 'ArrowDown', 3)).toEqual({ index: 1 });
    expect(stepPicker(2, 'ArrowDown', 3)).toEqual({ index: 2 });
    expect(stepPicker(1, 'ArrowUp', 3)).toEqual({ index: 0 });
    expect(stepPicker(0, 'ArrowUp', 3)).toEqual({ index: 0 });
  });

  it('Enter picks the highlighted row, and Esc closes', () => {
    expect(stepPicker(1, 'Enter', 3)).toBe('pick');
    expect(stepPicker(0, 'Escape', 0)).toBe('close');
  });

  it('Enter picks nothing from an empty list, and other keys are left alone', () => {
    expect(stepPicker(0, 'Enter', 0)).toBeNull();
    expect(stepPicker(0, 'ArrowDown', 0)).toEqual({ index: 0 });
    expect(stepPicker(0, 'a', 3)).toBeNull();
  });
});

describe('pickerStatus', () => {
  it('says why the list shows no rows: loading, failed, nothing open, or nothing matching', () => {
    expect(pickerStatus({ loading: true, failed: false, query: '', rows: 0 })).toBe('loading');
    expect(pickerStatus({ loading: false, failed: true, query: 'x', rows: 0 })).toBe('failed');
    expect(pickerStatus({ loading: false, failed: false, query: '', rows: 0 })).toBe('empty');
    expect(pickerStatus({ loading: false, failed: false, query: 'dog', rows: 0 })).toBe('no-match');
    expect(pickerStatus({ loading: false, failed: false, query: 'milk', rows: 2 })).toBe('rows');
  });

  it('a failed load wins over the rest', () => {
    expect(pickerStatus({ loading: false, failed: true, query: '', rows: 3 })).toBe('failed');
  });
});
