export interface Sum {
  text: string
  answer: number
  choices: number[]
}

export function createSum(
  round: number,
  random: () => number = Math.random,
): Sum {
  const between = (low: number, high: number) =>
    low + Math.floor(random() * (high - low + 1))

  let left = between(2, 9)
  let right = between(2, 9)
  let sign = '×'
  let answer = left * right
  if (round % 3 === 0) {
    left = between(10, 49)
    right = between(5, 49)
    sign = '+'
    answer = left + right
  } else if (round % 3 === 1) {
    right = between(5, 29)
    left = right + between(3, 40)
    sign = '-'
    answer = left - right
  }

  const lowest = answer - between(0, 3)
  const choices = Array.from({ length: 4 }, (_, index) => lowest + index)
  return { text: `${left} ${sign} ${right}`, answer, choices }
}
