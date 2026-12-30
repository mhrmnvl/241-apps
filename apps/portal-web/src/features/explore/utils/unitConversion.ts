interface Unit {
  label: string
  scale: number
  zero?: number
}

const METERS: Unit[] = [
  { label: 'mm', scale: 0.001 },
  { label: 'cm', scale: 0.01 },
  { label: 'm', scale: 1 },
  { label: 'km', scale: 1000 },
]
const GRAMS: Unit[] = [
  { label: 'mg', scale: 0.001 },
  { label: 'g', scale: 1 },
  { label: 'ons', scale: 100 },
  { label: 'kg', scale: 1000 },
  { label: 'ton', scale: 1_000_000 },
]
const MINUTES: Unit[] = [
  { label: 'detik', scale: 1 / 60 },
  { label: 'menit', scale: 1 },
  { label: 'jam', scale: 60 },
  { label: 'hari', scale: 1440 },
]
const CELSIUS: Unit[] = [
  { label: '°C', scale: 1 },
  { label: '°F', scale: 5 / 9, zero: 32 },
  { label: 'K', scale: 1, zero: 273.15 },
]

export const MEASURES = [
  { name: 'Panjang', units: METERS },
  { name: 'Berat', units: GRAMS },
  { name: 'Waktu', units: MINUTES },
  { name: 'Suhu', units: CELSIUS },
]

export function convertUnit(
  value: number,
  from: string,
  to: string,
): number | null {
  for (const { units } of MEASURES) {
    const source = units.find(({ label }) => label === from)
    const target = units.find(({ label }) => label === to)
    if (!source || !target) continue
    const base = (value - (source.zero ?? 0)) * source.scale
    return Number((base / target.scale + (target.zero ?? 0)).toPrecision(10))
  }
  return null
}
