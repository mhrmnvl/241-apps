export interface Word {
  indonesian: string
  english: string
  arabic: string
}

export const WORDS: Word[] = [
  { indonesian: 'Buku', english: 'Book', arabic: 'كِتَابٌ' },
  { indonesian: 'Pena', english: 'Pen', arabic: 'قَلَمٌ' },
  { indonesian: 'Masjid', english: 'Mosque', arabic: 'مَسْجِدٌ' },
  { indonesian: 'Sekolah', english: 'School', arabic: 'مَدْرَسَةٌ' },
  { indonesian: 'Guru', english: 'Teacher', arabic: 'مُعَلِّمٌ' },
  { indonesian: 'Murid', english: 'Student', arabic: 'طَالِبٌ' },
  { indonesian: 'Pintu', english: 'Door', arabic: 'بَابٌ' },
  { indonesian: 'Jam', english: 'Clock', arabic: 'سَاعَةٌ' },
  { indonesian: 'Air', english: 'Water', arabic: 'مَاءٌ' },
  { indonesian: 'Matahari', english: 'Sun', arabic: 'شَمْسٌ' },
  { indonesian: 'Bulan', english: 'Moon', arabic: 'قَمَرٌ' },
  { indonesian: 'Pohon', english: 'Tree', arabic: 'شَجَرَةٌ' },
]

export interface HiddenWord {
  word: string
  hint: string
}

export const HIDDEN_WORDS: HiddenWord[] = [
  { word: 'SANTRI', hint: 'Sebutan untuk murid pesantren.' },
  { word: 'SEPEDA', hint: 'Roda dua, dikayuh ke madrasah.' },
  { word: 'KALIGRAFI', hint: 'Seni menulis indah.' },
  { word: 'TADARUS', hint: "Membaca Al-Qur'an bersama-sama." },
  { word: 'PRAMUKA', hint: 'Berseragam cokelat, pandai tali-temali.' },
  { word: 'MIKROSKOP', hint: 'Alat melihat benda yang sangat kecil.' },
  { word: 'UPACARA', hint: 'Dimulai saat semua sudah berbaris rapi.' },
  { word: 'KAMUS', hint: 'Buku untuk mencari arti kata.' },
]
