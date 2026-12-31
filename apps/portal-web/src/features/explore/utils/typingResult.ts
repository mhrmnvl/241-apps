const LETTERS_PER_WORD = 5
const MINUTE_MS = 60_000

export function typingResult(goal: string, typed: string, elapsedMs: number) {
  const right = [...typed].filter(
    (letter, index) => letter === goal[index],
  ).length
  return {
    wordsPerMinute:
      elapsedMs > 0
        ? Math.round(right / LETTERS_PER_WORD / (elapsedMs / MINUTE_MS))
        : 0,
    accuracy: typed ? Math.round((right / typed.length) * 100) : 0,
  }
}
