export const SAMPLE_LETTERS = [
  {
    id: 'active',
    name: 'Keterangan siswa aktif',
    needs: ['Nama lengkap dan kelas', 'Keperluan suratnya'],
  },
  {
    id: 'legalize',
    name: 'Legalisasi ijazah',
    needs: ['Ijazah asli untuk dicocokkan', 'Fotokopi ijazah'],
  },
  {
    id: 'transfer',
    name: 'Pindah madrasah',
    needs: [
      'Permohonan tertulis dari orang tua',
      'Surat kesediaan menerima dari sekolah tujuan',
      'Buku perpustakaan sudah kembali',
    ],
  },
  {
    id: 'permit',
    name: 'Izin tidak masuk',
    needs: ['Nama lengkap dan kelas', 'Tanggal dan alasannya'],
  },
]

export const SAMPLE_BOOKS = [
  {
    id: 'prophets',
    spine: 'Kisah nabi',
    height: 88,
    text: 'Cerita para nabi untuk dibaca sebelum tidur.',
  },
  {
    id: 'science',
    spine: 'Sains',
    height: 72,
    text: 'Percobaan sederhana yang bisa dicoba di rumah.',
  },
  {
    id: 'novel',
    spine: 'Novel remaja',
    height: 94,
    text: 'Persahabatan, keluarga, dan keberanian berkata jujur.',
  },
  {
    id: 'dictionary',
    spine: 'Kamus Arab',
    height: 100,
    text: 'Teman setia di pelajaran Bahasa Arab.',
  },
  {
    id: 'comic',
    spine: 'Komik sejarah',
    height: 78,
    text: 'Peristiwa besar yang diceritakan lewat gambar.',
  },
  {
    id: 'poetry',
    spine: 'Puisi',
    height: 64,
    text: 'Kumpulan puisi pendek, cocok dibaca keras-keras.',
  },
  {
    id: 'biography',
    spine: 'Tokoh',
    height: 90,
    text: 'Perjalanan hidup orang yang tekun di bidangnya.',
  },
  {
    id: 'encyclopedia',
    spine: 'Ensiklopedia',
    height: 98,
    text: 'Jawaban singkat untuk pertanyaan yang aneh-aneh.',
  },
]
