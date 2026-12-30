export interface DayActivity {
  start: number
  title: string
  text: string
}

export const SAMPLE_DAY: DayActivity[] = [
  {
    start: 300,
    title: 'Subuh di rumah',
    text: 'Salat subuh, sarapan, lalu bersiap berangkat.',
  },
  {
    start: 390,
    title: 'Tiba di gerbang',
    text: 'Siswa datang dan bersalaman dengan guru yang berjaga.',
  },
  {
    start: 420,
    title: 'Tadarus pagi',
    text: "Membaca Al-Qur'an bersama sebelum pelajaran dimulai.",
  },
  {
    start: 450,
    title: 'Belajar di kelas',
    text: 'Pelajaran agama dan pelajaran umum bergantian.',
  },
  {
    start: 600,
    title: 'Istirahat',
    text: 'Jajan di kantin, main di lapangan, atau duduk di perpustakaan.',
  },
  {
    start: 630,
    title: 'Pelajaran berikutnya',
    text: 'Kembali ke kelas sampai menjelang zuhur.',
  },
  {
    start: 720,
    title: 'Zuhur berjamaah',
    text: 'Salat bersama di masjid, lalu makan siang.',
  },
  {
    start: 780,
    title: 'Pelajaran siang',
    text: 'Praktik, diskusi, dan tugas kelompok.',
  },
  {
    start: 930,
    title: 'Asar dan ekskul',
    text: 'Setelah salat asar, siswa berlatih di kegiatan pilihannya.',
  },
  {
    start: 1050,
    title: 'Pulang',
    text: 'Siswa kembali ke rumah sebelum magrib.',
  },
  {
    start: 1140,
    title: 'Malam mabit',
    text: 'Pada malam tertentu, siswa menginap untuk ibadah dan bina diri.',
  },
]

export interface Uniform {
  day: string
  name: string
  text: string
  top: string
  bottom: string
  scarf: string
}

export const SAMPLE_UNIFORMS: Uniform[] = [
  {
    day: 'Senin',
    name: 'Putih dan biru tua',
    text: 'Dipakai saat upacara, lengkap dengan peci dan kerudung putih.',
    top: '#ffffff',
    bottom: '#1d3b73',
    scarf: '#ffffff',
  },
  {
    day: 'Selasa',
    name: 'Biru muda dan cokelat',
    text: 'Seragam khas madrasah untuk hari belajar biasa.',
    top: '#a9bfe6',
    bottom: '#5b3a29',
    scarf: '#f2b134',
  },
  {
    day: 'Rabu',
    name: 'Batik madrasah',
    text: 'Batik dengan bawahan gelap.',
    top: '#5e9c82',
    bottom: '#12264f',
    scarf: '#dce6f7',
  },
  {
    day: 'Kamis',
    name: 'Pramuka',
    text: 'Seragam cokelat, dilanjutkan latihan pramuka.',
    top: '#d9a066',
    bottom: '#5b3a29',
    scarf: '#8a5a3b',
  },
  {
    day: 'Jumat',
    name: 'Baju muslim',
    text: 'Pakaian muslim yang rapi untuk salat Jumat.',
    top: '#dce6f7',
    bottom: '#33446a',
    scarf: '#a9bfe6',
  },
  {
    day: 'Sabtu',
    name: 'Olahraga',
    text: 'Kaus dan celana olahraga, dengan sepatu lapangan.',
    top: '#c2643c',
    bottom: '#12264f',
    scarf: '#12264f',
  },
]
