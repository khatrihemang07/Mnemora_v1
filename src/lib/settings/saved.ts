import { queryClient } from '../ipc/query-client';
import type { TimeFormat } from '../time/format';
import { readCore } from './core';
import { settingsQuery } from './queries';

/** The Time format as last read, for words made outside a component (a toast). */
export const savedTimeFormat = (): TimeFormat =>
  readCore(queryClient.getQueryData(settingsQuery.queryKey)?.values).timeFormat;
