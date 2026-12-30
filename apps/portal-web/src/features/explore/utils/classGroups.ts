export function readNames(text: string): string[] {
  return text
    .split(/[\n,]/)
    .map((name) => name.trim())
    .filter(Boolean)
}

export function makeGroups(
  names: string[],
  count: number,
  random: () => number = Math.random,
): string[][] {
  const left = [...names]
  const size = Math.min(count, names.length)
  const groups = Array.from({ length: size }, (): string[] => [])
  for (let turn = 0; left.length > 0; turn += 1) {
    const picked = left.splice(Math.floor(random() * left.length), 1)
    groups[turn % size]?.push(...picked)
  }
  return groups
}
