export const PAINTS = [
  { name: 'Biru tua', color: '#1d3b73' },
  { name: 'Biru langit', color: '#8fb1ea' },
  { name: 'Kuning', color: '#f2b134' },
  { name: 'Krem', color: '#fbe3a6' },
  { name: 'Jingga', color: '#e58a4e' },
  { name: 'Bata', color: '#c2643c' },
  { name: 'Hijau tua', color: '#0f5c4f' },
  { name: 'Hijau muda', color: '#7fb89d' },
  { name: 'Ungu', color: '#7c74a8' },
  { name: 'Merah muda', color: '#eba6b5' },
]

const GATE =
  'M240 24C125 112 48 217 48 399C48 451 50 503 57 545L240 610L423 545C430 503 432 451 432 399C432 217 355 112 240 24Z'

export interface PaintRegion {
  id: string
  label: string
  path: string
  scale?: number
  inside?: boolean
}

export const GATE_PATH = GATE
export const WINDOW_SCALE = 0.78

export const PAINT_REGIONS: PaintRegion[] = [
  { id: 'outer', label: 'Gerbang luar', path: GATE, scale: 1 },
  { id: 'middle', label: 'Gerbang tengah', path: GATE, scale: 0.89 },
  { id: 'sky', label: 'Langit', path: GATE, scale: WINDOW_SCALE },
  {
    id: 'sun',
    label: 'Matahari',
    path: 'M192 236a48 48 0 1 0 96 0a48 48 0 1 0 -96 0Z',
    inside: true,
  },
  {
    id: 'mountain',
    label: 'Gunung',
    path: 'M40 410L160 276L236 356L326 256L450 410V600H40Z',
    inside: true,
  },
  {
    id: 'field',
    label: 'Lapangan',
    path: 'M30 416C150 390 330 390 450 416V620H30Z',
    inside: true,
  },
  {
    id: 'road',
    label: 'Jalan',
    path: 'M218 452H262L318 620H162Z',
    inside: true,
  },
  {
    id: 'left-tree',
    label: 'Pohon kiri',
    path: 'M98 402a28 48 0 1 0 56 0a28 48 0 1 0 -56 0Z',
    inside: true,
  },
  {
    id: 'right-tree',
    label: 'Pohon kanan',
    path: 'M326 402a28 48 0 1 0 56 0a28 48 0 1 0 -56 0Z',
    inside: true,
  },
  {
    id: 'wall',
    label: 'Dinding',
    path: 'M166 372H314V452H166Z',
    inside: true,
  },
  {
    id: 'roof',
    label: 'Atap',
    path: 'M150 374L182 330H298L330 374Z',
    inside: true,
  },
  {
    id: 'door',
    label: 'Pintu',
    path: 'M220 452V414A20 20 0 0 1 260 414V452Z',
    inside: true,
  },
]
