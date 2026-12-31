import { GATE_PATH } from './coloring'

export interface CardTheme {
  name: string
  paper: string
  ink: string
  band: string
  sky: string
  sun: string
  hills: string
  field: string
}

export const CARD_GATE = GATE_PATH

export const CARD_THEMES: CardTheme[] = [
  {
    name: 'Siang',
    paper: '#dce6f7',
    ink: '#12264f',
    band: '#1d3b73',
    sky: '#bfd4f5',
    sun: '#f2b134',
    hills: '#8fb1ea',
    field: '#5e9c82',
  },
  {
    name: 'Senja',
    paper: '#fbe3a6',
    ink: '#12264f',
    band: '#c2643c',
    sky: '#fbc891',
    sun: '#f2b134',
    hills: '#7c74a8',
    field: '#0f5c4f',
  },
  {
    name: 'Malam',
    paper: '#12264f',
    ink: '#ffffff',
    band: '#f2b134',
    sky: '#1d3b73',
    sun: '#fbe3a6',
    hills: '#33446a',
    field: '#0f5c4f',
  },
]

const LONG_NAME = 11

export function nameSize(name: string): number {
  return Math.round(112 * Math.min(1, LONG_NAME / Math.max(name.length, 1)))
}
