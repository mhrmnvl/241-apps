export interface Lesson {
  start: string
  end: string
  name: string
}

const SLOTS = [
  ['07.00', '07.30'],
  ['07.30', '08.50'],
  ['08.50', '10.10'],
  ['10.10', '10.30'],
  ['10.30', '11.50'],
  ['11.50', '12.45'],
  ['12.45', '14.05'],
] as const

const SUBJECTS = [
  { day: 'Senin', names: ['Matematika', 'Bahasa Indonesia', 'Fikih', 'IPA'] },
  { day: 'Selasa', names: ['IPA', 'Bahasa Arab', 'Matematika', 'Seni budaya'] },
  {
    day: 'Rabu',
    names: ['Bahasa Inggris', "Al-Qur'an Hadis", 'IPS', 'Prakarya'],
  },
  {
    day: 'Kamis',
    names: ['Akidah Akhlak', 'Matematika', 'Bahasa Indonesia', 'Informatika'],
  },
  {
    day: 'Jumat',
    names: [
      'Sejarah Kebudayaan Islam',
      'Bahasa Inggris',
      'Tahfidz',
      'Mentoring',
    ],
  },
  { day: 'Sabtu', names: ['PJOK', 'PJOK', 'Bahasa Arab', 'Ekskul'] },
]

export const SAMPLE_TIMETABLE: { day: string; lessons: Lesson[] }[] =
  SUBJECTS.map(({ day, names: [first, second, third, fourth] }) => ({
    day,
    lessons: [
      day === 'Senin' ? 'Upacara' : 'Tadarus pagi',
      first,
      second,
      'Istirahat',
      third,
      day === 'Jumat' ? 'Salat Jumat' : 'Zuhur dan makan siang',
      fourth,
    ].map((name, index) => ({
      start: SLOTS[index]?.[0] ?? '',
      end: SLOTS[index]?.[1] ?? '',
      name: name ?? '',
    })),
  }))
