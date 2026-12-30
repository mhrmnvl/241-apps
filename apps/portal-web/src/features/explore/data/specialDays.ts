interface SpecialDaySource {
  name: string
  text: string
  monthDay?: string
  hijriDay?: string
}

export const SPECIAL_DAYS: SpecialDaySource[] = [
  {
    name: 'Awal Ramadhan',
    text: 'Sebulan berpuasa dan memperbanyak tilawah.',
    hijriDay: '1 Ramadhan',
  },
  {
    name: 'Idulfitri',
    text: 'Salat Id, lalu bersilaturahmi.',
    hijriDay: '1 Syawal',
  },
  {
    name: 'Iduladha',
    text: 'Hari berkurban dan berbagi.',
    hijriDay: '10 Dzulhijjah',
  },
  {
    name: 'Tahun Baru Islam',
    text: 'Awal bulan Muharram.',
    hijriDay: '1 Muharram',
  },
  {
    name: 'Hari Pendidikan Nasional',
    text: 'Hari lahir Ki Hajar Dewantara.',
    monthDay: '05-02',
  },
  {
    name: 'Hari Kemerdekaan',
    text: 'Upacara bendera dan lomba.',
    monthDay: '08-17',
  },
  {
    name: 'Hari Santri',
    text: 'Mengenang Resolusi Jihad 1945.',
    monthDay: '10-22',
  },
  {
    name: 'Hari Guru Nasional',
    text: 'Hari untuk berterima kasih kepada guru.',
    monthDay: '11-25',
  },
]
