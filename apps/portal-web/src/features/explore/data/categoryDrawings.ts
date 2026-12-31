import book from '@/features/landing/assets/coretan-club-book.svg'
import target from '@/features/landing/assets/coretan-club-target.svg'
import mosque from '@/features/landing/assets/coretan-campus-mosque.svg'
import board from '@/features/landing/assets/coretan-guest-class.svg'
import lantern from '@/features/landing/assets/coretan-lantern.svg'
import pen from '@/features/landing/assets/coretan-club-pen.svg'
import science from '@/features/landing/assets/coretan-science.svg'
import type { ExploreCategory } from './categories'

export const CATEGORY_DRAWINGS: Record<ExploreCategory, string> = {
  daily: mosque,
  learn: science,
  games: target,
  read: book,
  class: board,
  make: pen,
  play: lantern,
}
