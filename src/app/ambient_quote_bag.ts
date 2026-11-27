/** Fisher–Yates over a finite catalog. Randomness has no user-data input. */
export function createQuoteBag<T>(entries: readonly T[], random: () => number = Math.random) {
  if (!entries.length) throw new Error('EMPTY_QUOTE_CATALOG');
  let remaining: T[] = [];
  let previous: T | undefined;
  return {
    next(): T {
      if (!remaining.length) {
        remaining = [...entries];
        for (let i = remaining.length - 1; i > 0; i--) {
          const j = Math.floor(random() * (i + 1));
          [remaining[i], remaining[j]] = [remaining[j], remaining[i]];
        }
        const last = remaining.length - 1;
        // Playback consumes from the end. Keep every entry once per cycle.
        if (last > 0 && remaining[last] === previous) {
          [remaining[0], remaining[last]] = [remaining[last], remaining[0]];
        }
      }
      previous = remaining.pop()!;
      return previous;
    },
  };
}
