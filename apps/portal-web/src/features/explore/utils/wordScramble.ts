export function scramble(
  word: string,
  random: () => number = Math.random,
): string[] {
  const left = [...word]
  const mixed: string[] = []
  while (left.length > 0) {
    mixed.push(...left.splice(Math.floor(random() * left.length), 1))
  }
  return mixed.join('') === word ? [...mixed.slice(1), mixed[0] ?? ''] : mixed
}
