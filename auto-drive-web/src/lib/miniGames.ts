/** The mini games, each with its own weekly leaderboard. */
export type MiniGame = 'line-follower' | 'checkpoint';

export type LeaderboardEntry = {
  player: string;
  /** Their best time that week. */
  seconds: number;
};

/**
 * A competition week: Monday to Sunday, UTC, so it starts and ends at the
 * same moment for everyone.
 */
export type Week = {
  /** ISO week number, 1 to 53. */
  number: number;
  /** Monday and Sunday as calendar days, for formatDate(). */
  firstDay: Date;
  lastDay: Date;
};

const DAY_MS = 24 * 60 * 60 * 1000;

/** The calendar day of a UTC time, as a local date so it's never shown a day off. */
const calendarDay = (ms: number) => {
  const d = new Date(ms);
  return new Date(d.getUTCFullYear(), d.getUTCMonth(), d.getUTCDate());
};

/** The current week, then the ones before it, newest first. */
export function recentWeeks(count: number, now = Date.now()): Week[] {
  const today = Math.floor(now / DAY_MS) * DAY_MS;
  const monday = today - ((new Date(today).getUTCDay() + 6) % 7) * DAY_MS;

  return Array.from({ length: count }, (_, i) => {
    const start = monday - i * 7 * DAY_MS;
    // A week belongs to the year its Thursday is in.
    const thursday = start + 3 * DAY_MS;
    const newYear = Date.UTC(new Date(thursday).getUTCFullYear(), 0, 1);
    return {
      number: Math.floor((thursday - newYear) / (7 * DAY_MS)) + 1,
      firstDay: calendarDay(start),
      lastDay: calendarDay(start + 6 * DAY_MS),
    };
  });
}

/**
 * A game's results for one week, fastest first.
 *
 * TODO: always empty until the cloud keeps results. Runs don't say which game
 * they were for, and finished runs aren't stored by week.
 */
export function leaderboardFor(_game: MiniGame, _week: Week): LeaderboardEntry[] {
  return [];
}
