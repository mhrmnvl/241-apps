export interface QuizQuestion {
  question: string
  choices: string[]
  answer: string
  explanation: string
}

export const QUIZ_QUESTIONS: QuizQuestion[] = [
  {
    question: "Berapa jumlah surah dalam Al-Qur'an?",
    choices: ['110', '114', '120'],
    answer: '114',
    explanation: 'Dimulai dari Al-Fatihah dan ditutup dengan An-Nas.',
  },
  {
    question: 'Planet apa yang paling besar di tata surya?',
    choices: ['Saturnus', 'Bumi', 'Jupiter'],
    answer: 'Jupiter',
    explanation: 'Garis tengahnya sekitar sebelas kali garis tengah Bumi.',
  },
  {
    question: 'Salat wajib mana yang tiga rakaat?',
    choices: ['Magrib', 'Subuh', 'Asar'],
    answer: 'Magrib',
    explanation: 'Subuh dua rakaat, sedangkan asar empat rakaat.',
  },
  {
    question: 'Berapa hasil 12 × 12?',
    choices: ['124', '144', '148'],
    answer: '144',
    explanation: '12 × 10 = 120, lalu ditambah 12 × 2 = 24.',
  },
  {
    question: 'Ilmuwan muslim mana yang dikenal sebagai bapak aljabar?',
    choices: ['Ibnu Sina', 'Al-Khawarizmi', 'Ibnu Battutah'],
    answer: 'Al-Khawarizmi',
    explanation: 'Kata aljabar berasal dari judul bukunya.',
  },
  {
    question: 'Di bagian mana fotosintesis paling banyak terjadi?',
    choices: ['Akar', 'Bunga', 'Daun'],
    answer: 'Daun',
    explanation: 'Daun paling banyak mengandung klorofil.',
  },
]
