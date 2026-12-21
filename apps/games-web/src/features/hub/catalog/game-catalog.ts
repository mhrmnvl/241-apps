import type { Component } from 'vue'
import {
  Dices,
  Flame,
  Grid2x2,
  Grid3x3,
  LayoutGrid,
  Rocket,
  Swords,
  Zap,
} from '@lucide/vue'

export interface GameCatalogItem {
  id: string
  title: string
  description: string
  image: string
  imageAlt: string
  icon: Component
  status: 'READY' | 'COMING_SOON'
  badgeLabel: string
  bullets: string[]
  to?: string
  ctaLabel: string
}

export const GAME_CATALOG: readonly GameCatalogItem[] = [
  {
    id: 'kotak-bernomor',
    title: 'Kotak Bernomor',
    description:
      'Adu 2–4 kelompok memilih box hadiah misteri berisi soal PG, isian singkat, dan kartu kejutan (auto-fit 1 layar hingga ratusan kotak).',
    image: '/game-art/mystery-box-hero.webp',
    imageAlt: 'Ilustrasi 3D permainan Kotak Bernomor',
    icon: Grid3x3,
    status: 'READY',
    badgeLabel: 'Siap Main',
    bullets: [
      'Box hadiah 3D warna-warni & auto-fit 1 layar proyektor',
      'Kartu kejutan Bonus, Bom, dan Tukar Skor',
      'Timer melingkar, suara, Undo, & layar penuh',
    ],
    to: '/main/kotak-bernomor',
    ctaLabel: 'Mulai Kotak Bernomor',
  },
  {
    id: 'roda-putar',
    title: 'Roda Putar Soal',
    description:
      'Putar roda keberuntungan 8 segmen untuk menentukan taruhan 1×, 2×, 3× Jackpot, soal Rebutan semua tim, atau kejutan instan.',
    image: '/game-art/spin-wheel-hero.webp',
    imageAlt: 'Ilustrasi permainan Roda Putar Soal',
    icon: Dices,
    status: 'READY',
    badgeLabel: 'Siap Main',
    bullets: [
      'Roda interaktif berputar mulus + suara klik tiap segmen',
      'Mode Rebutan semua kelompok & taruhan 3× Jackpot',
      'Memakai Bank Soal yang sama dengan Kotak Bernomor',
    ],
    to: '/main/roda-putar',
    ctaLabel: 'Mulai Roda Putar',
  },
  {
    id: 'bom-waktu',
    title: 'Bom Waktu Kuis',
    description:
      'Estafet jawab cepat penuh adrenalin! Jawab benar untuk langsung mengoper bom ke tim berikutnya sebelum sumbu habis meledak.',
    image: '/game-art/time-bomb-hero.webp',
    imageAlt: 'Ilustrasi permainan Bom Waktu Kuis',
    icon: Flame,
    status: 'READY',
    badgeLabel: 'Siap Main',
    bullets: [
      'Mode sumbu normal atau Sumbu Rahasia acak makin tegang',
      'Jawaban benar langsung oper bom, salah tetap pegang',
      'Multi-ronde cepat, penalti ledakan, Undo, & podium',
    ],
    to: '/main/bom-waktu',
    ctaLabel: 'Mulai Bom Waktu',
  },
  {
    id: 'balap-roket',
    title: 'Balap Roket Kuis',
    description:
      'Balapan 2–4 roket kelompok di lintasan proyektor! Jawab soal untuk melaju dan aktifkan Turbo Streak 2× langkah menuju finis.',
    image: '/game-art/rocket-race-hero.webp',
    imageAlt: 'Ilustrasi permainan Balap Roket Kuis',
    icon: Rocket,
    status: 'READY',
    badgeLabel: 'Siap Main',
    bullets: [
      'Lintasan balap roket live 2–4 kelompok di 1 layar',
      'Mode Giliran atau Rebutan + bonus Turbo Streak 🔥',
      'Kontrol geser langkah manual, timer, & Undo 30 langkah',
    ],
    to: '/main/balap-roket',
    ctaLabel: 'Mulai Balap Roket',
  },
  {
    id: 'tarik-tambang',
    title: 'Tarik Tambang Kuis',
    description:
      'Bagi kelas menjadi 2 kubu besar! Jawab soal lebih cepat untuk menarik bendera tali melewati garis kemenangan lawan.',
    image: '/game-art/tug-of-war-hero.webp',
    imageAlt: 'Ilustrasi permainan Tarik Tambang Kuis',
    icon: Swords,
    status: 'READY',
    badgeLabel: 'Siap Main',
    bullets: [
      'Arena tarik tambang interaktif Kubu Kiri vs Kubu Kanan',
      'Mode Rebutan serentak atau Giliran bergantian',
      'Target 3–5 tarikan menang + geser tali manual & Undo',
    ],
    to: '/main/tarik-tambang',
    ctaLabel: 'Mulai Tarik Tambang',
  },
  {
    id: 'papan-poin',
    title: 'Papan Poin (Jeopardy)',
    description:
      'Matriks kategori bertingkat 100–500 poin ala kuis TV! Gabungkan beberapa paket mapel sekaligus plus kotak Taruhan Ganda 2×.',
    image: '/game-art/jeopardy-hero.webp',
    imageAlt: 'Ilustrasi permainan Papan Poin Jeopardy',
    icon: LayoutGrid,
    status: 'READY',
    badgeLabel: 'Siap Main',
    bullets: [
      'Gabung 1–5 paket mapel jadi kolom kategori otomatis',
      'Tingkat poin 100–500 + kotak 2× Taruhan Ganda acak',
      'Skor pop-up melayang, timer, Undo 30 langkah, & podium',
    ],
    to: '/main/papan-poin',
    ctaLabel: 'Mulai Papan Poin',
  },
  {
    id: 'bingo-strategi',
    title: 'Bingo Strategi',
    description:
      'Rebut petak pada papan 3×3 atau 4×4 untuk membentuk garis Bingo mendatar, menurun, atau diagonal sambil menghadang lawan!',
    image: '/game-art/bingo-hero.webp',
    imageAlt: 'Ilustrasi permainan Bingo Strategi',
    icon: Grid2x2,
    status: 'READY',
    badgeLabel: 'Siap Main',
    bullets: [
      'Papan taktik 3×3 cepat atau 4×4 untuk 2–3 kelompok',
      'Mode 1 Garis Menang atau Kumpul Garis (+300 Bingo Bonus)',
      'Garis menang menyala emas otomatis + ganti soal cadangan',
    ],
    to: '/main/bingo-strategi',
    ctaLabel: 'Mulai Bingo Strategi',
  },
  {
    id: 'adu-cepat-hp',
    title: 'Adu Cepat HP Siswa',
    description:
      'Siswa atau kelompok bergabung lewat HP masing-masing secara real-time bersama papan skor proyektor di depan kelas.',
    image: '/game-art/mobile-buzzer-preview.webp',
    imageAlt: 'Pratinjau mode multi-perangkat Adu Cepat HP Siswa',
    icon: Zap,
    status: 'COMING_SOON',
    badgeLabel: 'Segera Hadir',
    bullets: [
      'Direncanakan untuk v2 dengan server real-time di 241-apps',
      'Tetap memakai Bank Soal yang sudah dibuat hari ini',
    ],
    ctaLabel: 'Direncanakan v2',
  },
]
