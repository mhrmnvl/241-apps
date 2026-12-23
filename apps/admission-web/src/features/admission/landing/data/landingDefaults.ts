import type { LandingContent } from '../types'
import {
  HERO_DEFAULT,
  INFO_DEFAULT,
  LIFE_DEFAULT,
  STEPS_DEFAULT,
} from './landingDefaultsCore'

export const LANDING_DEFAULTS: LandingContent = {
  hero: HERO_DEFAULT,
  life: LIFE_DEFAULT,
  info: INFO_DEFAULT,
  steps: STEPS_DEFAULT,
  faq: {
    title: 'Pertanyaan seputar pendaftaran',
    description:
      'Jawaban singkat untuk hal yang sering ditanyakan calon santri dan orang tua.',
    items: [
      {
        question: 'Bagaimana cara memulai pendaftaran?',
        answer:
          'Pilih Mulai pendaftaran, lalu masuk dengan akunmu. Belum punya akun? Daftar dulu dengan email aktif.',
      },
      {
        question: 'Apakah formulir bisa diisi sedikit demi sedikit?',
        answer:
          'Bisa. Isi sebisanya, simpan, dan lanjutkan kapan saja dari akunmu. Pendaftaran baru diproses setelah kamu menekan kirim.',
      },
      {
        question: 'Berkas apa yang harus disiapkan?',
        answer:
          'Daftar lengkapnya ada di bagian Persyaratan di atas. Siapkan dalam bentuk JPG, PNG, atau PDF dengan ukuran di bawah 10 MB per berkas.',
      },
      {
        question: 'Bagaimana cara membayar biaya pendaftaran?',
        answer:
          'Transfer ke salah satu rekening yang tampil di langkah Pembayaran pada akunmu, lalu unggah bukti transfernya. Panitia akan memeriksanya.',
      },
      {
        question: 'Kapan kursiku dipastikan aman?',
        answer:
          'Setelah panitia mengonfirmasi pembayaranmu. Kursi setiap gelombang terbatas, jadi sebaiknya bayar lebih awal.',
      },
      {
        question: 'Bisakah data diubah setelah dikirim?',
        answer:
          'Data terkunci setelah dikirim. Kamu bisa mengubahnya lagi hanya jika panitia meminta perbaikan.',
      },
      {
        question: 'Bagaimana kalau ada berkas yang perlu diperbaiki?',
        answer:
          'Panitia akan menulis catatannya di akunmu. Baca catatannya, lalu unggah ulang berkas yang diminta.',
      },
      {
        question: 'Bagaimana cara mengetahui status pendaftaran?',
        answer:
          'Masuk ke akunmu. Status formulir, berkas, pembayaran, dan pengumuman dari panitia ada di sana.',
      },
    ],
  },
  stories: {
    label: 'Cerita keluarga MTs Persis 241 Al-Ikhlash',
    title: 'Dengar langsung dari mereka yang menjalaninya.',
    description:
      'Kisah alumni dan orang tua tentang belajar, tumbuh, dan berproses bersama MTs Persis 241 Al-Ikhlash.',
    items: [
      {
        kind: 'Cerita alumni',
        quote:
          'Di MTs Persis 241 Al-Ikhlash saya belajar bahwa ilmu bukan hanya untuk dihafal, tetapi untuk diamalkan. Kebiasaan baik yang ditanamkan guru-guru di sini masih saya bawa sampai sekarang.',
        name: 'Nama alumni',
        position: 'Posisi atau profesi saat ini',
        tags: ['Alumni · Lulus 20XX'],
        photo: null,
        placeholder: true,
      },
      {
        kind: 'Cerita orang tua',
        quote:
          'Anak kami berangkat sekolah dengan senang dan pulang membawa banyak cerita. Kami melihat sendiri ia tumbuh lebih mandiri, rajin beribadah, dan percaya diri.',
        name: 'Nama orang tua',
        position: 'Pekerjaan atau profesi saat ini',
        tags: ['Orang tua santri aktif · Kelas 7'],
        photo: null,
        placeholder: true,
      },
      {
        kind: 'Cerita orang tua',
        quote:
          'Dulu saya belajar di sini, dan sekarang saya mempercayakan anak saya di tempat yang sama. Nilai-nilai yang saya terima dulu masih terjaga, dan itu membuat kami tenang.',
        name: 'Nama orang tua',
        position: 'Pekerjaan atau profesi saat ini',
        tags: ['Alumni · Lulus 20XX', 'Orang tua santri aktif'],
        photo: null,
        placeholder: true,
      },
    ],
  },
  closing: {
    title: 'Sampai bertemu di MTs Persis 241 Al-Ikhlash.',
    description:
      'Mulai dengan satu akun. Lengkapi formulir, kirim berkas, dan ikuti perkembangan pendaftaran dari rumah.',
    registerLabel: 'Mulai pendaftaran',
    requirementsLabel: 'Periksa persyaratan terlebih dahulu',
    photo: {
      image: { src: '/hero/rapat-orangtua.webp' },
      alt: 'Orang tua santri menghadiri pertemuan di MTs Persis 241 Al-Ikhlash',
    },
  },
}
