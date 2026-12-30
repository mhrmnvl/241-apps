const EARLY_MINUTES = 10
const SLEEP_MINUTES = 8 * 60
const DAY_MINUTES = 24 * 60

export function morningPlan(
  bell: number,
  travel: number,
  ready: number,
  fajr: number | null,
) {
  const leave = bell - EARLY_MINUTES - travel
  const wake = Math.min(leave - ready, fajr ?? DAY_MINUTES)
  const sleep = (wake - SLEEP_MINUTES + DAY_MINUTES) % DAY_MINUTES
  return { sleep, wake, leave }
}
