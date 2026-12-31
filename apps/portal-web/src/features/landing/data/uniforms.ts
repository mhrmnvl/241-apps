import { OUTFIT_NAMES, type SchoolOutfit } from '@/shared/outfits'
import blazer from '../assets/uniform-blazer.svg'
import blueGold from '../assets/uniform-blue-gold.svg'
import logoBatik from '../assets/uniform-logo-batik.svg'
import scout from '../assets/uniform-scout.svg'
import sports from '../assets/uniform-sports.svg'
import whiteBrown from '../assets/uniform-white-brown.svg'

interface OutfitDetails {
  text: string
  drawing: string
  hasSquareHeadscarf: boolean
}

interface Outfit extends OutfitDetails {
  id: SchoolOutfit
  name: string
}

const DETAILS: Record<SchoolOutfit, OutfitDetails> = {
  WHITE_BROWN: {
    text: 'Putra: kemeja putih dan celana cokelat. Putri: blus krem, rok cokelat, dan kerudung kuning khas.',
    drawing: whiteBrown,
    hasSquareHeadscarf: true,
  },
  BLUE_GOLD: {
    text: 'Putra: kemeja biru berlengan emas dan celana hitam. Putri: blus biru bermanset emas, rok hitam, dan kerudung biru sewarna blusnya.',
    drawing: blueGold,
    hasSquareHeadscarf: true,
  },
  LOGO_BATIK: {
    text: 'Putra: kemeja batik biru bermotif logo dan celana hitam. Putri: blus batik yang sama, rok hitam, dan kerudung hitam.',
    drawing: logoBatik,
    hasSquareHeadscarf: true,
  },
  SCOUT: {
    text: 'Putra: seragam pramuka dan celana cokelat tua. Putri: seragam pramuka, rok cokelat tua, dan kerudung cokelat pramuka.',
    drawing: scout,
    hasSquareHeadscarf: true,
  },
  SPORTS: {
    text: 'Putra: kaus dan celana biru. Putri: kaus lengan panjang, rok, celana biru, dan kerudung geblus hitam yang panjang. Dipakai saat ada pelajaran olahraga.',
    drawing: sports,
    hasSquareHeadscarf: false,
  },
  BLAZER: {
    text: 'Dipakai staf Rijaalul Ghad dan Ummahatul Ghad (RG-UG), organisasi siswa seperti OSIS di SMP.',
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
