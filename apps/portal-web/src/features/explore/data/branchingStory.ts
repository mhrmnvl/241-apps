interface StoryPage {
  id: string
  text: string
  choices: { label: string; to: string }[]
}

export const STORY_START = 'start'

export const STORY: StoryPage[] = [
  {
    id: 'start',
    text: 'Jam istirahat. Di pinggir lapangan ada dompet tergeletak. Tidak ada siapa-siapa di dekatnya.',
    choices: [
      { label: 'Ambil dan buka', to: 'open' },
      { label: 'Biarkan saja', to: 'leave' },
    ],
  },
  {
    id: 'open',
    text: 'Isinya kartu pelajar teman kelas sebelah dan uang iuran. Temanmu berbisik, "Ambil sedikit, tidak akan ketahuan."',
    choices: [
      { label: 'Serahkan ke guru piket', to: 'teacher' },
      { label: 'Cari pemiliknya', to: 'owner' },
      { label: 'Ambil sedikit', to: 'take' },
    ],
  },
  {
    id: 'leave',
    text: 'Sepulang sekolah, seorang teman duduk sendirian di tangga. Uang iuran kelasnya hilang bersama dompetnya.',
    choices: [
      { label: 'Beri tahu tempatnya', to: 'tell' },
      { label: 'Pura-pura tidak tahu', to: 'quiet' },
    ],
  },
  {
    id: 'take',
    text: 'Uangnya ada di sakumu. Sepanjang pelajaran, tidak ada yang bisa kamu simak.',
    choices: [
      { label: 'Kembalikan dan mengaku', to: 'admit' },
      { label: 'Diam saja', to: 'quiet' },
    ],
  },
  {
    id: 'teacher',
    text: 'Guru piket mengumumkannya. Pemiliknya datang berlari, lega sekali. Namamu tidak disebut, dan kamu tidak keberatan.',
    choices: [],
  },
  {
    id: 'owner',
    text: 'Tiga kelas kamu datangi sampai ketemu. Sejak itu kalian sering pulang bareng.',
    choices: [],
  },
  {
    id: 'tell',
    text: 'Dompetnya masih di sana. Terlambat sedikit, tetapi kamu tetap menolong.',
    choices: [],
  },
  {
    id: 'admit',
    text: 'Berat mengatakannya. Pemiliknya diam sebentar, lalu berterima kasih karena kamu jujur.',
    choices: [],
  },
  {
    id: 'quiet',
    text: 'Tidak ada yang tahu. Tetapi setiap lewat lapangan, kamu ingat lagi. Besok masih bisa diperbaiki.',
    choices: [],
  },
]
