import { describe, expect, it } from 'vitest';
import {
  depthRange,
  indentPlace,
  outdentPlace,
  placeAt,
  samePlace,
  stepAmongSiblings,
  type TreeRow,
  targetDepth,
} from './indent-math';

const r = (id: string, depth: number): TreeRow => ({ id, depth });

// A (B (C), D), E, F (G)
const rows = [r('A', 0), r('B', 1), r('C', 2), r('D', 1), r('E', 0), r('F', 0), r('G', 1)];

describe('depthRange', () => {
  it('is top level only at the very top', () => {
    expect(depthRange(rows, 0)).toEqual({ min: 0, max: 0 });
  });
  it('allows one level under the row above, down to the level of the row below', () => {
    // between C (2) and D (1): 1 to 3
    expect(depthRange(rows, 3)).toEqual({ min: 1, max: 3 });
    // between D (1) and E (0): 0 to 2
    expect(depthRange(rows, 4)).toEqual({ min: 0, max: 2 });
  });
  it('right under a parent can only be its first child', () => {
    // between A (0) and B (1)
    expect(depthRange(rows, 1)).toEqual({ min: 1, max: 1 });
  });
  it('after the last row anything from top level to one under it', () => {
    expect(depthRange(rows, rows.length)).toEqual({ min: 0, max: 2 });
  });
});

describe('targetDepth', () => {
  it('keeps its own level with no sideways travel', () => {
    expect(targetDepth(rows, 5, 0, 0, 20)).toBe(0);
  });
  it('shifted right by one step becomes a child of the row above', () => {
    expect(targetDepth(rows, 5, 0, 22, 20)).toBe(1);
  });
  it('shifted left by one step moves up a level', () => {
    expect(targetDepth(rows, 4, 1, -20, 20)).toBe(0);
  });
  it('rounds to the nearest step and stays within the range', () => {
    expect(targetDepth(rows, 5, 0, 9, 20)).toBe(0);
    expect(targetDepth(rows, 5, 0, 11, 20)).toBe(1);
    expect(targetDepth(rows, 5, 0, 200, 20)).toBe(1);
    expect(targetDepth(rows, 0, 2, -200, 20)).toBe(0);
    expect(targetDepth(rows, 1, 0, 0, 20)).toBe(1);
  });
});

describe('placeAt', () => {
  it('top level between two top-level rows', () => {
    // between E and F at level 0 (after E's place; E has no children)
    expect(placeAt(rows, 5, 0)).toEqual({ depth: 0, parent: null, before: 'E', after: 'F' });
  });
  it('as the next top-level sibling after a whole subtree', () => {
    // after D, before E: level 0 sits after A (A's subtree ends at D)
    expect(placeAt(rows, 4, 0)).toEqual({ depth: 0, parent: null, before: 'A', after: 'E' });
  });
  it('as the first child of the row above', () => {
    expect(placeAt(rows, 5, 1)).toEqual({ depth: 1, parent: 'E', before: null, after: null });
  });
  it('as a later child, after the previous sibling subtree', () => {
    // between C and D at level 1: sibling above is B, below is D, parent A
    expect(placeAt(rows, 3, 1)).toEqual({ depth: 1, parent: 'A', before: 'B', after: 'D' });
  });
  it('as a grandchild under the row above', () => {
    expect(placeAt(rows, 4, 2)).toEqual({ depth: 2, parent: 'D', before: null, after: null });
  });
  it('after the last row, as a sibling or a child', () => {
    expect(placeAt(rows, rows.length, 0)).toEqual({
      depth: 0,
      parent: null,
      before: 'F',
      after: null,
    });
    expect(placeAt(rows, rows.length, 1)).toEqual({
      depth: 1,
      parent: 'F',
      before: 'G',
      after: null,
    });
    expect(placeAt(rows, rows.length, 2)).toEqual({
      depth: 2,
      parent: 'G',
      before: null,
      after: null,
    });
  });
});

describe('samePlace', () => {
  it('compares parent and siblings', () => {
    const a = placeAt(rows, 5, 0);
    expect(samePlace(a, placeAt(rows, 5, 0))).toBe(true);
    expect(samePlace(a, placeAt(rows, 5, 1))).toBe(false);
  });
});

describe('stepAmongSiblings', () => {
  it('steps over a sibling, not over its subtree rows', () => {
    // A down: past E
    expect(stepAmongSiblings(rows, 'A', 1)).toEqual({ before: 'E', after: 'F' });
    // F up: before E
    expect(stepAmongSiblings(rows, 'F', -1)).toEqual({ before: 'A', after: 'E' });
  });
  it('moves inside a parent only', () => {
    expect(stepAmongSiblings(rows, 'B', 1)).toEqual({ before: 'D', after: null });
    expect(stepAmongSiblings(rows, 'D', -1)).toEqual({ before: null, after: 'B' });
  });
  it('is none at the ends and for an only child', () => {
    expect(stepAmongSiblings(rows, 'B', -1)).toBeNull();
    expect(stepAmongSiblings(rows, 'D', 1)).toBeNull();
    expect(stepAmongSiblings(rows, 'C', 1)).toBeNull();
    expect(stepAmongSiblings(rows, 'zz', 1)).toBeNull();
  });
});

describe('indentPlace (⌘])', () => {
  it('goes under the sibling above, after its Sub-tasks', () => {
    // E under A: A's last child is D
    expect(indentPlace(rows, 'E')).toEqual({ depth: 1, parent: 'A', before: 'D', after: null });
  });
  it('under a sibling with no Sub-tasks it is the first and only', () => {
    expect(indentPlace(rows, 'F')).toEqual({ depth: 1, parent: 'E', before: null, after: null });
  });
  it('a Sub-task goes under the Sub-task above it', () => {
    expect(indentPlace(rows, 'D')).toEqual({ depth: 2, parent: 'B', before: 'C', after: null });
  });
  it('is none for the first of its siblings and for unknown rows', () => {
    expect(indentPlace(rows, 'A')).toBeNull();
    expect(indentPlace(rows, 'B')).toBeNull();
    expect(indentPlace(rows, 'C')).toBeNull();
    expect(indentPlace(rows, 'zz')).toBeNull();
  });
});

describe('outdentPlace (⌘[)', () => {
  it('goes up one level, right after its old parent', () => {
    // D out of A: top level, between A and E
    expect(outdentPlace(rows, 'D')).toEqual({ depth: 0, parent: null, before: 'A', after: 'E' });
    // G out of F: last, after F
    expect(outdentPlace(rows, 'G')).toEqual({ depth: 0, parent: null, before: 'F', after: null });
  });
  it('from a deeper level lands among the grandparent’s children', () => {
    // C out of B: Sub-task of A, between B and D
    expect(outdentPlace(rows, 'C')).toEqual({ depth: 1, parent: 'A', before: 'B', after: 'D' });
  });
  it('is none at top level', () => {
    expect(outdentPlace(rows, 'A')).toBeNull();
    expect(outdentPlace(rows, 'zz')).toBeNull();
  });
});
