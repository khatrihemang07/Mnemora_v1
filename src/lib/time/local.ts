import type { LocalNow } from '../ipc/bindings';

const pad = (n: number) => String(n).padStart(2, '0');

/** `YYYY-MM-DD` of `now` on the device's calendar. */
export const localDate = (now: Date): string =>
  `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;

/** `HH:MM` of `now` on the device's clock. */
export const localTime = (now: Date): string => `${pad(now.getHours())}:${pad(now.getMinutes())}`;

/** What every date-dependent command is told: the device's today, now and offset from UTC. */
export const localNow = (now: Date = new Date()): LocalNow => ({
  today: localDate(now),
  now: localTime(now),
  offset_min: -now.getTimezoneOffset(),
});
