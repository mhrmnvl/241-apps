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
