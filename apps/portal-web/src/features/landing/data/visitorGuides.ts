import { sectionHref } from './landingSections'

export const VISITOR_GUIDES = [
  {
    id: 'applicant',
    label: 'Calon siswa',
    links: [
      { to: sectionHref('ppdb'), label: 'Cara mendaftar' },
      { to: sectionHref('kunjungan'), label: 'Lihat madrasah langsung' },
      { to: sectionHref('seragam'), label: 'Seragam madrasah' },
      { to: sectionHref('ekskul'), label: 'Ekstrakurikuler' },
      { to: '/brochure', label: 'Brosur satu lembar' },
    ],
  },
  {
    id: 'parent',
    label: 'Orang tua',
    links: [
      { to: sectionHref('aman'), label: 'Kalau anak dirundung' },
      { to: sectionHref('jadwal'), label: 'Jam belajar' },
      { to: sectionHref('kalender'), label: 'Kalender kegiatan' },
      { to: sectionHref('surat'), label: 'Layanan surat' },
      { to: sectionHref('kontak'), label: 'Nomor dan alamat' },
    ],
  },
  {
    id: 'student',
    label: 'Siswa',
    links: [
      { to: '/explore', label: 'Alat belajar dan permainan' },
      { to: sectionHref('karya'), label: 'Mading' },
      { to: sectionHref('perpustakaan'), label: 'Koleksi perpustakaan' },
      { to: sectionHref('besok'), label: 'Persiapan untuk besok' },
      { to: '/announcements', label: 'Pengumuman' },
    ],
  },
  {
    id: 'guest',
    label: 'Alumni dan tamu',
    links: [
      { to: sectionHref('perjalanan'), label: 'Perjalanan madrasah' },
      { to: sectionHref('cerita'), label: 'Cerita warga madrasah' },
      { to: sectionHref('dukung'), label: 'Dukung madrasah' },
      { to: '/gallery', label: 'Galeri kegiatan' },
      { to: sectionHref('kontak'), label: 'Nomor dan alamat' },
    ],
  },
]
