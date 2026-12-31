import { OUTFIT_NAMES, type SchoolOutfit } from '@/shared/outfits'
import blazer from '../assets/uniform-blazer.svg'
import blueGold from '../assets/uniform-blue-gold.svg'
import logoBatik from '../assets/uniform-logo-batik.svg'
import scout from '../assets/uniform-scout.svg'
import sports from '../assets/uniform-sports.svg'
import whiteBrown from '../assets/uniform-white-brown.svg'

interface OutfitDetails {
  boys: string
  girls: string
  worn?: string
  drawing: string
  hasSquareHeadscarf: boolean
}

interface Outfit extends OutfitDetails {
  id: SchoolOutfit
  name: string
}

const DETAILS: Record<SchoolOutfit, OutfitDetails> = {
  WHITE_BROWN: {
    boys: 'Kemeja putih dan celana cokelat.',
    girls: 'Blus krem, rok cokelat, dan kerudung khoas kuning.',
    drawing: whiteBrown,
    hasSquareHeadscarf: true,
  },
  BLUE_GOLD: {
    boys: 'Kemeja biru berlengan emas dan celana hitam.',
    girls: 'Blus biru bermanset emas, rok hitam, dan kerudung khoas hitam.',
    drawing: blueGold,
    hasSquareHeadscarf: true,
  },
  LOGO_BATIK: {
    boys: 'Kemeja batik biru bermotif logo dan celana hitam.',
    girls: 'Blus batik yang sama, rok hitam, dan kerudung khoas hitam.',
    drawing: logoBatik,
    hasSquareHeadscarf: true,
  },
  SCOUT: {
    boys: 'Seragam pramuka dan celana cokelat tua.',
    girls: 'Seragam pramuka, rok cokelat tua, dan kerudung cokelat pramuka.',
    drawing: scout,
    hasSquareHeadscarf: true,
  },
  SPORTS: {
    boys: 'Kaus dan celana biru.',
    girls:
      'Kaus lengan panjang, rok, celana biru, dan kerudung geblus hitam yang panjang.',
    worn: 'Saat ada pelajaran olahraga',
    drawing: sports,
    hasSquareHeadscarf: false,
  },
  BLAZER: {
    boys: 'Staf Rijalul Ghad.',
    girls: 'Staf Ummahatul Ghad.',
    worn: 'Oleh staf organisasi siswa, seperti OSIS di SMP',
    drawing: blazer,
    hasSquareHeadscarf: false,
  },
}

function toOutfit({ value, label }: (typeof OUTFIT_NAMES)[number]): Outfit {
  return { id: value, name: label, ...DETAILS[value] }
}

const [first, ...others] = OUTFIT_NAMES

export const OUTFITS: [Outfit, ...Outfit[]] = [
  toOutfit(first),
  ...others.map(toOutfit),
]
