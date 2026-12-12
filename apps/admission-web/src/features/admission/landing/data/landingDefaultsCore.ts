import type {
  LandingHeroContent,
  LandingInfoContent,
  LandingLifeContent,
  LandingStepsContent,
} from '../types'

export const HERO_DEFAULT: LandingHeroContent = {
  eyebrow: 'Penerimaan Santri Baru · MTs Persis 241 Al-Ikhlash',
  titleLines: ['Di sini, cerita', 'barumu dimulai.'],
  description:
    'Kenali lingkungan belajarmu, siapkan langkah berikutnya. Pendaftaran santri baru MTs Persis 241 Al-Ikhlash dimulai dari sini.',
  registerLabel: 'Mulai pendaftaran',
  guideLabel: 'Lihat cara mendaftar',
  exploreLabel: 'Mengenal MTs Persis 241 Al-Ikhlash lebih dekat',
  photoNoteLines: ['Awal langkah.', 'Banyak cerita.'],
  schoolPhoto: {
    image: { src: '/hero/baiat.webp' },
    alt: "Santri berbaris khidmat dalam upacara bai'at di MTs Persis 241 Al-Ikhlash",
    caption: "Bai'at santri, upacara rutin di MTs Persis 241 Al-Ikhlash",
  },
  studyPhoto: {
    image: { src: '/hero/tahfidz.webp' },
    alt: "Santri menghafal Al-Qur'an bersama pembimbing",
    title: "Tahfidz Al-Qur'an",
    tag: 'Program unggulan',
  },
}

export const LIFE_DEFAULT: LandingLifeContent = {
  label: 'Mengenal MTs Persis 241 Al-Ikhlash',
  titleLines: ['Ada cerita', 'di setiap sudutnya.'],
  description:
    'Sebelum menjadi bagian dari MTs Persis 241 Al-Ikhlash, lihat lebih dekat suasana yang akan menjadi bagian dari cerita sekolahmu.',
  footnote: 'Setiap perjalanan dimulai dengan mengenal.',
  linkLabel: 'Lihat jadwal pendaftaran',
  photos: [
    {
      image: { src: '/hero/baiat.webp' },
      alt: "Santri berbaris khidmat dalam upacara bai'at",
      title: "Bai'at Santri",
      caption:
        'Upacara rutin tempat santri berikrar dan menumbuhkan kedisiplinan.',
    },
    {
      image: { src: '/hero/tahfidz.webp' },
      alt: "Santri menghafal Al-Qur'an bersama pembimbing",
      title: "Tahfidz Al-Qur'an",
      caption:
        "Program unggulan madrasah untuk mencetak generasi penghafal Al-Qur'an.",
    },
    {
      image: { src: '/hero/mabit-rg.webp' },
      alt: 'Santri mengikuti mabit Rijaalul Ghad',
      title: 'Mabit Rijaalul Ghad',
      caption:
        'Program pembentukan iman, takwa, dan karakter santri melalui bina malam.',
    },
    {
      image: { src: '/hero/mabit-ug.webp' },
      alt: 'Santriwati mengikuti mabit Ummahatul Ghad',
      title: 'Mabit Ummahatul Ghad',
      caption: 'Bina malam untuk membentuk karakter dan kedekatan santriwati.',
    },
    {
      image: { src: '/hero/rapat-orangtua.webp' },
      alt: 'Orang tua santri menghadiri pertemuan di madrasah',
      title: 'Rapat Orang Tua',
      caption: 'Madrasah dan orang tua berjalan bersama.',
    },
    {
      image: { src: '/hero/inhouse-training.webp' },
      alt: 'Guru mengikuti in-house training',
      title: 'In-House Training Guru',
      caption: 'Guru terus belajar demi mutu pendidikan yang lebih baik.',
    },
    {
      image: { src: '/hero/rapat-evaluasi.webp' },
      alt: 'Guru dan staf dalam rapat evaluasi',
      title: 'Rapat Evaluasi',
      caption: 'Evaluasi bersama agar pembelajaran terus membaik.',
    },
  ],
}

export const INFO_DEFAULT: LandingInfoContent = {
  title: 'Informasi PPDB',
  description: 'Poster dan informasi terbaru seputar penerimaan santri baru.',
  posters: [],
}

export const STEPS_DEFAULT: LandingStepsContent = {
  title: 'Tahapan pendaftaran',
  description:
    'Lima langkah dari membuat akun sampai pengumuman hasil, semuanya bisa diselesaikan dari rumah.',
  items: [
    {
      title: 'Buat akun',
      description:
        'Daftar dengan email aktif, lalu masuk untuk memulai pendaftaran.',
    },
    {
      title: 'Isi formulir',
      description:
        'Lengkapi data diri, orang tua atau wali, alamat, sekolah asal, dan prestasi. Bisa dilanjutkan kapan saja sebelum dikirim.',
    },
    {
      title: 'Unggah berkas',
      description:
        'Foto atau pindai dokumen persyaratan, lalu unggah dari akunmu.',
    },
    {
      title: 'Bayar biaya pendaftaran',
      description:
        'Unggah bukti pembayaran. Kursimu terjamin setelah panitia mengonfirmasinya.',
    },
    {
      title: 'Kirim dan pantau',
      description:
        'Kirim pendaftaran, lalu pantau status dan pengumuman. Jika ada yang perlu diperbaiki, panitia akan memberi catatan.',
    },
  ],
}
