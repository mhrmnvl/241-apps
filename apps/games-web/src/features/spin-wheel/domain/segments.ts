import type { WheelSegment } from './types'

const W0: WheelSegment = {
  id: 'w0',
  kind: 'QUESTION_1X',
  label: 'SOAL 1×',
  sublabel: 'Normal',
  fill: '#0284c7',
  text: '#ffffff',
}

const W1: WheelSegment = {
  id: 'w1',
  kind: 'QUESTION_2X',
  label: '2× POIN',
  sublabel: 'Ganda',
  fill: '#059669',
  text: '#ffffff',
}

const W2: WheelSegment = {
  id: 'w2',
  kind: 'BONUS',
  label: 'BONUS',
  sublabel: 'Gratis!',
  fill: '#d97706',
  text: '#ffffff',
}

const W3: WheelSegment = {
  id: 'w3',
  kind: 'QUESTION_1X',
  label: 'SOAL 1×',
  sublabel: 'Normal',
  fill: '#7c3aed',
  text: '#ffffff',
}

const W4: WheelSegment = {
  id: 'w4',
  kind: 'REBUTAN',
  label: 'REBUTAN',
  sublabel: 'Semua Tim',
  fill: '#0891b2',
  text: '#ffffff',
}

const W5: WheelSegment = {
  id: 'w5',
  kind: 'BOMB',
  label: 'ZONK!',
  sublabel: 'Kena Bom',
  fill: '#e11d48',
  text: '#ffffff',
}

const W6: WheelSegment = {
  id: 'w6',
  kind: 'QUESTION_3X',
  label: '3× POIN',
  sublabel: 'Jackpot!',
  fill: '#ea580c',
  text: '#ffffff',
}

const W7: WheelSegment = {
  id: 'w7',
  kind: 'SWAP',
  label: 'TUKAR',
  sublabel: 'Skor Tim',
  fill: '#db2777',
  text: '#ffffff',
}

const SEGMENTS_WITH_SURPRISE: readonly WheelSegment[] = [
  W0,
  W1,
  W2,
  W3,
  W4,
  W5,
  W6,
  W7,
]

const SEGMENTS_PURE: readonly WheelSegment[] = [
  W0,
  W1,
  W4,
  W3,
  W6,
  {
    id: 'p5',
    kind: 'QUESTION_1X',
    label: 'SOAL 1×',
    sublabel: 'Normal',
    fill: '#2563eb',
    text: '#ffffff',
  },
  {
    id: 'p6',
    kind: 'QUESTION_2X',
    label: '2× POIN',
    sublabel: 'Ganda',
    fill: '#16a34a',
    text: '#ffffff',
  },
  {
    id: 'p7',
    kind: 'REBUTAN',
    label: 'REBUTAN',
    sublabel: 'Semua Tim',
    fill: '#9333ea',
    text: '#ffffff',
  },
]

export function getWheelSegments(
  enableSurprises: boolean,
): readonly WheelSegment[] {
  return enableSurprises ? SEGMENTS_WITH_SURPRISE : SEGMENTS_PURE
}
