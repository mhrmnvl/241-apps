import type {
  ChoiceKey,
  MultipleChoiceQuestion,
  QuestionItem,
  QuestionPack,
  ShortAnswerQuestion,
} from './types'

export const SEED_PACK_IDS = ['seed-mts-umum', 'seed-mts-sains'] as const

const SEED_TIMESTAMP = '2026-12-09T00:00:00.000Z'

function mc(
  id: string,
  prompt: string,
  opts: [string, string, string, string],
  correctKey: ChoiceKey,
  points?: number,
): MultipleChoiceQuestion {
  return {
    id,
    type: 'MULTIPLE_CHOICE',
    prompt,
    options: [
      { key: 'A', text: opts[0] },
      { key: 'B', text: opts[1] },
      { key: 'C', text: opts[2] },
      { key: 'D', text: opts[3] },
    ],
    correctKey,
    ...(points !== undefined ? { points } : {}),
  }
}

function sa(
  id: string,
  prompt: string,
  answer: string,
  points?: number,
): ShortAnswerQuestion {
  return {
    id,
    type: 'SHORT_ANSWER',
    prompt,
    answer,
    ...(points !== undefined ? { points } : {}),
  }
}

const GENERAL_QUESTIONS: QuestionItem[] = [
  mc(
    'seed-u-1',
    'Jumlah rukun Islam yang wajib diketahui setiap muslim adalah...',
    ['4', '5', '6', '7'],
    'B',
  ),
  mc(
    'seed-u-2',
    'Surah pertama dalam mushaf Al-Quran adalah...',
    ['Al-Baqarah', 'An-Nas', 'Al-Fatihah', 'Al-Ikhlas'],
    'C',
  ),
  sa(
    'seed-u-3',
    'Siapakah nama nabi terakhir yang diutus kepada seluruh umat manusia?',
    'Nabi Muhammad SAW',
  ),
  mc(
    'seed-u-4',
    'Kota tempat hijrah Nabi Muhammad SAW bersama para sahabat adalah...',
    ['Makkah', 'Madinah', 'Thaif', 'Damaskus'],
    'B',
  ),
  sa(
    'seed-u-5',
    'Bulan kesembilan dalam kalender Hijriah yang diwajibkan berpuasa adalah bulan...',
    'Ramadhan',
  ),
  mc(
    'seed-u-6',
    'Proklamasi Kemerdekaan Indonesia dibacakan pada tanggal...',
    ['17 Agustus 1945', '10 November 1945', '28 Oktober 1928', '1 Juni 1945'],
    'A',
  ),
  sa(
    'seed-u-7',
    'Sebutkan semboyan negara Indonesia yang tertulis pada pita Garuda Pancasila!',
    'Bhinneka Tunggal Ika',
  ),
  mc(
    'seed-u-8',
    'Pulau terbesar di Indonesia berdasarkan luas wilayahnya adalah...',
    ['Jawa', 'Sumatra', 'Kalimantan', 'Sulawesi'],
    'C',
  ),
  sa(
    'seed-u-9',
    'Hukum bacaan tajwid ketika nun sukun bertemu huruf ba adalah...',
    'Iqlab',
    150,
  ),
  mc(
    'seed-u-10',
    'Bahasa Arab dari kata "buku" adalah...',
    ['Qalamun', 'Kitabun', 'Maktabun', 'Madrasatun'],
    'B',
  ),
  sa(
    'seed-u-11',
    'Shalat sunnah yang dikerjakan pada malam hari di bulan Ramadhan disebut shalat...',
    'Tarawih',
  ),
  mc(
    'seed-u-12',
    'Sila keempat Pancasila dilambangkan dengan gambar...',
    ['Bintang', 'Pohon Beringin', 'Kepala Banteng', 'Padi dan Kapas'],
    'C',
  ),
]

const SAINS_QUESTIONS: QuestionItem[] = [
  mc(
    'seed-s-1',
    'Proses tumbuhan hijau membuat makanan dengan bantuan cahaya matahari disebut...',
    ['Respirasi', 'Fotosintesis', 'Evaporasi', 'Adaptasi'],
    'B',
  ),
  sa('seed-s-2', 'Berapakah hasil dari 12 × 8?', '96'),
  mc(
    'seed-s-3',
    'Planet terdekat dari Matahari dalam tata surya kita adalah...',
    ['Venus', 'Mars', 'Merkurius', 'Bumi'],
    'C',
  ),
  sa(
    'seed-s-4',
    'Gas utama yang dihirup manusia saat bernapas adalah...',
    'Oksigen (O2)',
  ),
  mc(
    'seed-s-5',
    'Perubahan wujud benda dari cair menjadi gas disebut...',
    ['Membeku', 'Mencair', 'Menguap', 'Menyublim'],
    'C',
  ),
  sa(
    'seed-s-6',
    'Sebuah persegi memiliki panjang sisi 9 cm. Berapakah kelilingnya?',
    '36 cm',
  ),
  mc(
    'seed-s-7',
    'Satuan internasional (SI) untuk mengukur suhu adalah...',
    ['Celcius', 'Fahrenheit', 'Reamur', 'Kelvin'],
    'D',
    150,
  ),
  sa('seed-s-8', 'Jika 3x = 27, berapakah nilai x?', '9'),
  mc(
    'seed-s-9',
    'Organ tubuh manusia yang berfungsi memompa darah ke seluruh tubuh adalah...',
    ['Paru-paru', 'Jantung', 'Ginjal', 'Hati'],
    'B',
  ),
  sa(
    'seed-s-10',
    'Berapakah jumlah sudut dalam sebuah segitiga?',
    '180 derajat',
  ),
  mc(
    'seed-s-11',
    'Bilangan prima terkecil adalah...',
    ['1', '2', '3', '5'],
    'B',
  ),
  sa(
    'seed-s-12',
    'Bagian sel tumbuhan yang memberi warna hijau dan berperan dalam fotosintesis adalah...',
    'Kloroplas (Klorofil)',
    150,
  ),
]

export function createSeedPacks(): QuestionPack[] {
  return [
    {
      schemaVersion: 1,
      id: SEED_PACK_IDS[0],
      title: 'Pengetahuan Umum & Keislaman MTs',
      subject: 'Umum & PAI',
      description:
        'Paket contoh siap main berisi 12 soal campuran pilihan ganda dan isian singkat.',
      createdAt: SEED_TIMESTAMP,
      updatedAt: SEED_TIMESTAMP,
      questions: GENERAL_QUESTIONS.map((q) => ({ ...q })),
    },
    {
      schemaVersion: 1,
      id: SEED_PACK_IDS[1],
      title: 'Sains & Matematika Ringan',
      subject: 'IPA & Matematika',
      description:
        'Paket contoh siap main berisi 12 soal campuran IPA dan Matematika tingkat MTs.',
      createdAt: SEED_TIMESTAMP,
      updatedAt: SEED_TIMESTAMP,
      questions: SAINS_QUESTIONS.map((q) => ({ ...q })),
    },
  ]
}
