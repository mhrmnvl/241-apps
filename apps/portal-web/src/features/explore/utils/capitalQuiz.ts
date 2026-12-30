import { PROVINCES } from '../data/provinces'

const STEP = 11
const DISTANCES = [4, 13]

export function capitalQuestion(turn: number) {
  const place = (turn * STEP) % PROVINCES.length
  const { province = '', capital: answer = '' } = PROVINCES[place] ?? {}
  const choices = DISTANCES.map(
    (distance) =>
      PROVINCES[(place + distance) % PROVINCES.length]?.capital ?? '',
  )
  choices.splice(turn % 3, 0, answer)
  return { province, answer, choices }
}
