export const MONTH_NAMES = [
  'Januari',
  'Februari',
  'Maret',
  'April',
  'Mei',
  'Juni',
  'Juli',
  'Agustus',
  'September',
  'Oktober',
  'November',
  'Desember',
] as const

export const WEEKDAY_NAMES = [
  'Minggu',
  'Senin',
  'Selasa',
  'Rabu',
  'Kamis',
  'Jumat',
  'Sabtu',
] as const

export const HIJRI_MONTH_NAMES = [
  'Muharram',
  'Safar',
  'Rabiul Awal',
  'Rabiul Akhir',
  'Jumadil Awal',
  'Jumadil Akhir',
  'Rajab',
  "Sya'ban",
  'Ramadhan',
  'Syawal',
  "Dzulqa'dah",
  'Dzulhijjah',
] as const

export const GENDER_LABELS: Record<string, string> = {
  MALE: 'Laki-laki',
  FEMALE: 'Perempuan',
}

export const ATTENDANCE_STATUS_LABELS: Record<
  'PRESENT' | 'LATE' | 'SICK' | 'EXCUSED' | 'ABSENT',
  string
> = {
  PRESENT: 'Hadir',
  LATE: 'Terlambat',
  SICK: 'Sakit',
  EXCUSED: 'Izin',
  ABSENT: 'Alpa',
}

export const PARENT_RELATION_LABELS: Record<
  'FATHER' | 'MOTHER' | 'GUARDIAN',
  string
> = {
  FATHER: 'Ayah',
  MOTHER: 'Ibu',
  GUARDIAN: 'Wali',
}

export function genderInitial(gender: string | null | undefined): string {
  return GENDER_LABELS[gender ?? '']?.charAt(0) ?? '-'
}

export function semesterLabel(type: string | null | undefined): string {
  const name = type?.trim() ?? ''
  if (name.toUpperCase() === 'ODD') return 'Ganjil'
  if (name.toUpperCase() === 'EVEN') return 'Genap'
  return name || '-'
}
