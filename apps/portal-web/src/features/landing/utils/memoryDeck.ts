export interface MemoryCard {
  id: number
  symbol: string
}

export function createDeck(
  symbols: string[],
  random: () => number = Math.random,
): MemoryCard[] {
  const deck = [...symbols, ...symbols].map((symbol, id) => ({ id, symbol }))
  for (let last = deck.length - 1; last > 0; last -= 1) {
    const [card] = deck.splice(Math.floor(random() * (last + 1)), 1)
    if (card) deck.push(card)
  }
  return deck
}
