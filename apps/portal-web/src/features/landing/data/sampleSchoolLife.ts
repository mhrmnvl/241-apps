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
