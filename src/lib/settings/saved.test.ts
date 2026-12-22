import { describe, expect, it } from 'vitest';
import { queryClient } from '../ipc/query-client';
import { settingsQuery } from './queries';
import { savedTimeFormat } from './saved';

describe('savedTimeFormat', () => {
  it('is the Time format last read, 12-hour until 24-hour is chosen', () => {
    expect(savedTimeFormat()).toBe('12h');
    queryClient.setQueryData(settingsQuery.queryKey, {
      values: { 'core.time_format': '24h' },
      schema: [],
    });
    expect(savedTimeFormat()).toBe('24h');
    queryClient.clear();
  });
});
