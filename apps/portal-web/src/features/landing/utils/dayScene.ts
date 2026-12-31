export interface DayActivity {
  start: number
  title: string
  text: string
}

export const DAY_START = 300
export const DAY_END = 1260
const SUNRISE = 345
const SUNSET = 1080

const SKY_COLORS: [number, [number, number, number]][] = [
  [DAY_START, [18, 38, 79]],
  [325, [96, 106, 160]],
  [SUNRISE, [251, 212, 160]],
  [400, [253, 240, 214]],
  [480, [220, 230, 247]],
  [720, [191, 212, 245]],
  [960, [220, 230, 247]],
  [1010, [253, 240, 214]],
  [1060, [251, 200, 145]],
  [1100, [124, 116, 168]],
  [1140, [18, 38, 79]],
]

function progress(minute: number, from: number, to: number): number {
  return Math.min(1, Math.max(0, (minute - from) / (to - from)))
}

export function clockText(minute: number): string {
  const hour = String(Math.floor(minute / 60)).padStart(2, '0')
  return `${hour}.${String(minute % 60).padStart(2, '0')}`
}

export function minuteOf(time: string): number {
  const [hour = 0, minute = 0] = time.split(':').map(Number)
  return hour * 60 + minute
}

export function activityAt(
  activities: DayActivity[],
  minute: number,
): DayActivity | undefined {
  return activities.filter((activity) => activity.start <= minute).at(-1)
}

export function skyColor(minute: number): string {
  const next = SKY_COLORS.findIndex(([start]) => start > minute)
  const [from, first] = SKY_COLORS.at(next > 0 ? next - 1 : -1) ?? [
    0,
    [0, 0, 0],
  ]
  const [to, second] = SKY_COLORS.at(next) ?? [0, first]
  const part = from === to ? 0 : progress(minute, from, to)
  return `rgb(${first.map((value, index) => Math.round(value + ((second[index] ?? value) - value) * part)).join(' ')})`
}

export function nightLevel(minute: number): number {
  return minute < 720
    ? 1 - progress(minute, 315, 370)
    : progress(minute, 1070, 1140)
}

export function sunPosition(minute: number): { left: number; top: number } {
  const part = (minute - SUNRISE) / (SUNSET - SUNRISE)
  return { left: 6 + 88 * part, top: 74 - 62 * Math.sin(Math.PI * part) }
}

function dayPoints(starts: number[]): [number, number][] {
  return [
    ...starts.map((start, index): [number, number] => [
      start,
      (index + 0.5) / starts.length,
    ]),
    [DAY_END, 1],
  ]
}

function between(value: number, points: [number, number][]): number {
  const next = points.findIndex(([from]) => from >= value)
  const [toFrom, toResult] = points.at(next) ?? [0, 0]
  const [from, result] = points[next - 1] ?? [toFrom, toResult]
  return from === toFrom
    ? toResult
    : result + (toResult - result) * progress(value, from, toFrom)
}

export function dayPosition(starts: number[], minute: number): number {
  return between(minute, dayPoints(starts))
}

export function minuteAt(starts: number[], position: number): number {
  const minute = between(
    position,
    dayPoints(starts).map(([start, place]) => [place, start]),
  )
  return Math.round(minute / 5) * 5
}
