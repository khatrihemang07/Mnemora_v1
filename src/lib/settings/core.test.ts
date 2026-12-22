import { describe, expect, it } from 'vitest';
import { readCore } from './core';

describe('readCore font', () => {
  it('defaults to serif when nothing is saved', () => {
    expect(readCore().font).toBe('serif');
  });
  it('reads a saved choice', () => {
    expect(readCore({ 'core.font': 'sans' }).font).toBe('sans');
  });
  it('falls back to serif for a value it does not know', () => {
    expect(readCore({ 'core.font': 'mono' }).font).toBe('serif');
    expect(readCore({ 'core.font': 3 }).font).toBe('serif');
  });
});

describe('readCore pageWidth', () => {
  it('defaults to default when nothing is saved', () => {
    expect(readCore().pageWidth).toBe('default');
  });
  it('reads a saved choice', () => {
    expect(readCore({ 'core.page_width': 'wide' }).pageWidth).toBe('wide');
  });
  it('falls back to default for a value it does not know', () => {
    expect(readCore({ 'core.page_width': 'huge' }).pageWidth).toBe('default');
    expect(readCore({ 'core.page_width': 3 }).pageWidth).toBe('default');
  });
});

describe('the time format', () => {
  it('is 12-hour until 24-hour is chosen', () => {
    expect(readCore().timeFormat).toBe('12h');
    expect(readCore({ 'core.time_format': '24h' }).timeFormat).toBe('24h');
  });
});
