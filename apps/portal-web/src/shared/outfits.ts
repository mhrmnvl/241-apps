import type { components } from '@mts241alikhlash/portal-api'

export type SchoolOutfit = components['schemas']['SchoolOutfit']

export const OUTFIT_NAMES = [
  { value: 'WHITE_BROWN', label: 'Putih dan cokelat' },
  { value: 'BLUE_GOLD', label: 'Biru dan emas' },
  { value: 'LOGO_BATIK', label: 'Batik logo' },
  { value: 'SCOUT', label: 'Pramuka' },
  { value: 'SPORTS', label: 'Olahraga' },
  { value: 'BLAZER', label: 'Jas' },
] as const satisfies { value: SchoolOutfit; label: string }[]
