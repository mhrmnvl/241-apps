const SIDES = 6

export function throwDice(
  count: number,
  random: () => number = Math.random,
): number[] {
  const results = Array.from({ length: SIDES }, () => 0)
  for (let turn = 0; turn < count; turn += 1) {
    const side = Math.floor(random() * SIDES)
    results[side] = (results[side] ?? 0) + 1
  }
  return results
}
