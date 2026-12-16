import { describe, expect, it } from 'vitest';
import { paramsToClear } from './leave-params';

const onReflection = { tab: true, reflection: true, conversation: false };

describe('paramsToClear', () => {
  it('"Ask about this" leaves the Reflection and its tab for the new Conversation', () => {
    expect(paramsToClear(onReflection, true)).toEqual(['tab', 'reflection']);
  });

  it('a new Conversation from the Reflections tab keeps the open Reflection for coming back', () => {
    expect(paramsToClear(onReflection, false)).toEqual(['tab']);
  });

  it('also ends the Conversation that was open', () => {
    expect(paramsToClear({ tab: false, reflection: false, conversation: true }, true)).toEqual([
      'conversation',
    ]);
  });

  it('clears nothing that is not there', () => {
    expect(paramsToClear({ tab: false, reflection: false, conversation: false }, true)).toEqual([]);
  });
});
