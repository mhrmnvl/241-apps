const HIGHEST = 100

export function readScores(text: string): number[] {
  return text
    .split(/[\s,;]+/)
    .filter((part) => /^\d+$/.test(part))
    .map(Number)
    .filter((score) => score <= HIGHEST)
}

export function neededScore(scores: number[], target: number): number {
  const sum = scores.reduce((total, score) => total + score, 0)
  return Math.ceil(Number((target * (scores.length + 1) - sum).toFixed(6)))
}
