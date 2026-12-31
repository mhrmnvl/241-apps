import type { ExploreCategory } from './categories'

export interface Stamp {
  id: string
  category: ExploreCategory
  label: string
  task: string
}

export const STAMPS: Stamp[] = [
  {
    id: 'challenge',
    category: 'daily',
    label: 'Tekun',
    task: 'Jalani tantangan tiga hari beruntun',
  },
  {
    id: 'memorization',
    category: 'daily',
    label: 'Hafalan',
    task: 'Susun rencana hafalanmu',
  },
  {
    id: 'study',
    category: 'daily',
    label: 'Jadwal',
    task: 'Isi tiga hari jadwal belajar',
  },
  {
    id: 'tasks',
    category: 'daily',
    label: 'Tugas',
    task: 'Selesaikan semua tugas malam ini',
  },
  {
    id: 'focus',
    category: 'daily',
    label: 'Fokus',
    task: 'Selesaikan satu waktu fokus',
  },
  {
    id: 'grade',
    category: 'daily',
    label: 'Nilai',
    task: 'Hitung rata-rata nilaimu',
  },
  {
    id: 'savings',
    category: 'daily',
    label: 'Nabung',
    task: 'Hitung lama menabung',
  },
  {
    id: 'dhikr',
    category: 'daily',
    label: 'Zikir',
    task: 'Selesaikan tiga bacaan zikir',
  },
  {
    id: 'breath',
    category: 'daily',
    label: 'Tenang',
    task: 'Bernapas pelan tiga putaran',
  },
  {
    id: 'shape',
    category: 'learn',
    label: 'Bangun',
    task: 'Ganti bangun yang diukur',
  },
  { id: 'unit', category: 'learn', label: 'Satuan', task: 'Ubah satu ukuran' },
  {
    id: 'digits',
    category: 'learn',
    label: 'Angka',
    task: 'Baca lima angka Arab',
  },
  { id: 'atom', category: 'learn', label: 'Atom', task: 'Buka lima atom' },
  {
    id: 'math',
    category: 'games',
    label: 'Hitung',
    task: 'Selesaikan satu ronde hitung cepat',
  },
  { id: 'letters', category: 'games', label: 'Kata', task: 'Susun tiga kata' },
  {
    id: 'puzzle',
    category: 'games',
    label: 'Geser',
    task: 'Rapikan gambar yang teracak',
  },
  {
    id: 'row',
    category: 'games',
    label: 'Sejajar',
    task: 'Main tiga sejajar sampai selesai',
  },
  {
    id: 'drums',
    category: 'games',
    label: 'Hadrah',
    task: 'Tabuh rebana delapan kali',
  },
  {
    id: 'capital',
    category: 'games',
    label: 'Kota',
    task: 'Tebak lima ibu kota berturut-turut',
  },
  {
    id: 'lights',
    category: 'games',
    label: 'Lampu',
    task: 'Ingat lima lampu berurutan',
  },
  {
    id: 'maze',
    category: 'games',
    label: 'Labirin',
    task: 'Sampai ke masjid lewat labirin',
  },
  {
    id: 'typing',
    category: 'games',
    label: 'Ketik',
    task: 'Ketik satu kalimat sampai habis',
  },
  {
    id: 'words',
    category: 'games',
    label: 'Bahasa',
    task: 'Buka enam kartu kata',
  },
  { id: 'verses', category: 'read', label: 'Ayat', task: 'Baca keempat ayat' },
  { id: 'pantun', category: 'read', label: 'Pantun', task: 'Baca tiga pantun' },
  {
    id: 'glossary',
    category: 'read',
    label: 'Istilah',
    task: 'Cari satu istilah madrasah',
  },
  {
    id: 'groups',
    category: 'class',
    label: 'Regu',
    task: 'Bagi nama menjadi kelompok',
  },
  { id: 'score', category: 'class', label: 'Skor', task: 'Catat sepuluh poin' },
  {
    id: 'story',
    category: 'class',
    label: 'Cerita',
    task: 'Temukan dua akhir cerita',
  },
  {
    id: 'flash',
    category: 'class',
    label: 'Kilat',
    task: 'Hafalkan tiga kartu buatanmu',
  },
  {
    id: 'dice',
    category: 'class',
    label: 'Dadu',
    task: 'Lempar dadu seratus kali',
  },
  {
    id: 'morse',
    category: 'class',
    label: 'Morse',
    task: 'Kirim satu pesan Morse',
  },
  {
    id: 'reaction',
    category: 'class',
    label: 'Sigap',
    task: 'Uji tanganmu tiga kali',
  },
  {
    id: 'plant',
    category: 'class',
    label: 'Kebun',
    task: 'Siram tanaman tiga hari',
  },
  {
    id: 'pattern',
    category: 'make',
    label: 'Pola',
    task: 'Simpan satu pola buatanmu',
  },
  {
    id: 'coloring',
    category: 'make',
    label: 'Warna',
    task: 'Warnai delapan bagian gerbang',
  },
  {
    id: 'drawing',
    category: 'make',
    label: 'Gambar',
    task: 'Simpan satu gambar buatanmu',
  },
  {
    id: 'letter',
    category: 'make',
    label: 'Surat',
    task: 'Segel surat untuk dirimu nanti',
  },
  { id: 'card', category: 'make', label: 'Kartu', task: 'Simpan kartu namamu' },
  {
    id: 'lantern',
    category: 'play',
    label: 'Lentera',
    task: 'Temukan semua lentera yang ada di situs ini',
  },
]
