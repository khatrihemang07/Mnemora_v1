/** "1 task", "3 tasks": a count with its noun, for a day heading's summary. */
export const countLabel = (n: number, one: string, many = `${one}s`): string =>
  `${n} ${n === 1 ? one : many}`;
