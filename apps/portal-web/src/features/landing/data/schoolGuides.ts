import { BookHeart, HandCoins, Handshake, Presentation } from '@lucide/vue'
import type { SchoolProfileSafetyGuides } from '../types'

export const SCHOOL_COMPARISON = [
  {
    topic: 'Jenjang',
    islamic: 'Setara SMP, kelas VII sampai IX',
    general: 'Kelas VII sampai IX',
  },
  {
    topic: 'Pembina',
    islamic: 'Kementerian Agama',
    general: 'Kementerian Pendidikan Dasar dan Menengah',
  },
  {
    topic: 'Pelajaran umum',
    islamic: 'Matematika, IPA, IPS, bahasa, dan lainnya',
    general: 'Matematika, IPA, IPS, bahasa, dan lainnya',
  },
  {
    topic: 'Pelajaran agama',
    islamic:
      "Al-Qur'an Hadis, Akidah Akhlak, Fikih, Sejarah Kebudayaan Islam, dan Bahasa Arab",
    general: 'Satu mata pelajaran agama',
  },
  {
    topic: 'Setelah lulus',
    islamic: 'Bisa ke MA, SMA, SMK, atau pesantren',
    general: 'Bisa ke SMA, MA, SMK, atau pesantren',
  },
]

export interface SafetyGuide {
  id: keyof SchoolProfileSafetyGuides
  label: string
  steps: string[]
}

export const SAFETY_GUIDES: SafetyGuide[] = [
  {
    id: 'victim',
    label: 'Aku yang mengalami',
    steps: [
      'Ini bukan salahmu. Menjauh dulu ke tempat yang ada orang lain.',
      'Ceritakan kepada guru, wali kelas, atau orang tua yang kamu percaya.',
      'Simpan pesan atau foto yang menyakitimu. Jangan dibalas.',
      'Kalau belum didengar, ceritakan lagi kepada orang dewasa lain.',
    ],
  },
  {
    id: 'witness',
    label: 'Aku melihat teman dirundung',
    steps: [
      'Jangan ikut menonton, menertawakan, atau menyebarkan videonya.',
      'Ajak temanmu pergi dari sana kalau aman bagimu.',
      'Segera beri tahu guru yang paling dekat.',
      'Temani temanmu setelahnya, supaya ia tidak sendirian.',
    ],
  },
  {
    id: 'parent',
    label: 'Saya orang tua',
    steps: [
      'Dengarkan sampai selesai, tanpa menyalahkan anak.',
      'Catat waktu, tempat, dan siapa saja yang ada di sana.',
      'Hubungi wali kelas atau guru BK, lalu sepakati langkah berikutnya.',
      'Kalau anak terluka atau terancam, utamakan keselamatan dan bantuan medis.',
    ],
  },
]

export const SUPPORT_WAYS = [
  {
    title: 'Berbagi ilmu',
    icon: Presentation,
    text: 'Alumni dan orang tua bisa mengisi kelas tamu tentang pekerjaannya.',
  },
  {
    title: 'Menyumbang buku',
    icon: BookHeart,
    text: 'Buku bacaan yang masih layak menambah pilihan di perpustakaan.',
  },
  {
    title: 'Bekerja sama',
    icon: Handshake,
    text: 'Lembaga dan usaha setempat bisa membuka kunjungan atau lomba bersama.',
  },
  {
    title: 'Berinfak',
    icon: HandCoins,
    text: 'Rekening resmi hanya diberikan langsung oleh madrasah. Tanyakan dulu, jangan percaya nomor yang beredar.',
  },
]
