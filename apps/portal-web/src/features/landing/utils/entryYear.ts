const LAST_PRIMARY_GRADE = 6
const FIRST_MONTH = 7

export interface RoadStop {
  year: string
  text: string
}

function schoolYear(start: number): string {
  return `${start}/${start + 1}`
}

export function entryRoad(grade: number, today: string): RoadStop[] {
  const [year = 0, month = 0] = today.split('-').map(Number)
  const current = month >= FIRST_MONTH ? year : year - 1
  const entry = current + LAST_PRIMARY_GRADE - grade + 1
  return [
    { year: schoolYear(current), text: `Kelas ${grade} SD atau MI` },
    { year: schoolYear(entry), text: 'Masuk MTs, kelas VII' },
    { year: schoolYear(entry + 1), text: 'Kelas VIII' },
    { year: schoolYear(entry + 2), text: 'Kelas IX' },
    { year: `${entry + 3}`, text: 'Lulus, lanjut ke MA, SMA, atau SMK' },
  ]
}
