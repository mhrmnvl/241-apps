import { packText, unpackText } from '@/shared/utils/savedList'

export interface Flashcard {
  front: string
  back: string
}

export function packCards(cards: Flashcard[]): string[] {
  return cards.map(({ front, back }) => `${packText(front)}|${packText(back)}`)
}

export function unpackCards(packed: string[]): Flashcard[] {
  return packed
    .map((item) => {
      const [front = '', back = ''] = item.split('|').map(unpackText)
      return { front, back }
    })
    .filter(({ front, back }) => front && back)
}
