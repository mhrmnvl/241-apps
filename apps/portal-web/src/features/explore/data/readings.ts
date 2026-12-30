export interface Verse {
  arabic: string
  meaning: string
  source: string
}

export const VERSES: Verse[] = [
  {
    arabic: 'رَبِّ زِدْنِي عِلْمًا',
    meaning: 'Ya Tuhanku, tambahkanlah ilmu kepadaku.',
    source: 'Taha 20:114',
  },
  {
    arabic: 'رَبِّ اشْرَحْ لِي صَدْرِي وَيَسِّرْ لِي أَمْرِي',
    meaning: 'Ya Tuhanku, lapangkanlah dadaku dan mudahkanlah urusanku.',
    source: 'Taha 20:25-26',
  },
  {
    arabic: 'رَبِّ ارْحَمْهُمَا كَمَا رَبَّيَانِي صَغِيرًا',
    meaning:
      'Ya Tuhanku, sayangilah keduanya sebagaimana mereka mendidikku pada waktu kecil.',
    source: "Al-Isra' 17:24",
  },
  {
    arabic: 'رَبَّنَا آتِنَا فِي الدُّنْيَا حَسَنَةً وَفِي الْآخِرَةِ حَسَنَةً وَقِنَا عَذَابَ النَّارِ',
    meaning:
      'Ya Tuhan kami, berilah kami kebaikan di dunia dan kebaikan di akhirat, dan lindungilah kami dari azab neraka.',
    source: 'Al-Baqarah 2:201',
  },
]

export const PANTUN: string[][] = [
  [
    'Jalan pagi melewati sawah,',
    'kaki basah terkena embun.',
    'Rajin belajar jangan menyerah,',
    'ilmu tumbuh bertahun-tahun.',
  ],
  [
    'Burung pipit hinggap di dahan,',
    'terbang lagi menjelang petang.',
    'Kalau salah jangan bertahan,',
    'minta maaf, hati pun tenang.',
  ],
  [
    'Hujan turun membasahi bumi,',
    'payung dibuka berwarna biru.',
    'Duduk tenang, catat yang rapi,',
    'ilmu masuk, hormat pada guru.',
  ],
  [
    'Buah jambu, buah kedondong,',
    'dimakan ramai di beranda.',
    'Kalau teman perlu ditolong,',
    'jangan tunggu sampai diminta.',
  ],
  [
    'Kayuh sepeda lewat jembatan,',
    'berhenti sebentar membeli jamu.',
    'Banyak bertanya bukan kelemahan,',
    'itu jalan menambah ilmu.',
  ],
  [
    'Ke dapur ibu membuat lepat,',
    'lepat dibungkus daun pisang.',
    'Azan terdengar, ambil tempat,',
    'saf dirapatkan, hati pun lapang.',
  ],
]
