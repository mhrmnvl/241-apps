export const EXPLORE_CATEGORIES = [
  {
    id: 'daily',
    label: 'Untuk setiap hari',
    text: 'Tantangan, rencana hafalan, tugas, dan tabungan.',
  },
  {
    id: 'learn',
    label: 'Meja belajar',
    text: 'Bangun, satuan, angka Arab, dan atom.',
  },
  {
    id: 'games',
    label: 'Main sebentar',
    text: 'Hitung cepat, labirin, rebana, dan tebak kota.',
  },
  {
    id: 'read',
    label: 'Baca pelan-pelan',
    text: 'Ayat, pantun, dan istilah madrasah.',
  },
  {
    id: 'class',
    label: 'Bareng di kelas',
    text: 'Bagi kelompok, papan skor, dan kartu hafalan.',
  },
  {
    id: 'make',
    label: 'Buat, lalu simpan',
    text: 'Pola, gambar, surat, dan kartu nama.',
  },
  {
    id: 'play',
    label: 'Pojok bermain',
    text: 'Kuis, pasangan kartu, dan fakta madrasah.',
  },
] as const

export type ExploreCategory = (typeof EXPLORE_CATEGORIES)[number]['id']
