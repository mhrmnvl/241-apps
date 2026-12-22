import type { ErrorMapping } from './error-handler'

export const profileErrors: ErrorMapping[] = [
  [
    (m) => m.includes('is already registered'),
    'Data tersebut (NIK/Email/No. HP) sudah terdaftar pada pengguna lain.',
  ],
  [
    (m) => m.includes('is already linked to the profile'),
    'Platform sosial media tersebut sudah ditambahkan pada profil ini.',
  ],
  [
    (m) => m.includes('attach an address to'),
    'Tidak dapat menambahkan alamat karena pengguna tidak memiliki relasi sebagai siswa atau pegawai.',
  ],
  [
    (m) => m.includes('social media') && m.includes('not found'),
    'Data sosial media tidak ditemukan.',
  ],
  [
    (m) => m.includes('profile') && m.includes('not found'),
    'Data profil tidak ditemukan.',
  ],

  [
    (m) => m.includes('nip') && m.includes('already'),
    'NIP tersebut sudah terdaftar pada pegawai lain.',
  ],
  [
    (m) => m.includes('nuptk') && m.includes('already'),
    'NUPTK tersebut sudah terdaftar pada pegawai lain.',
  ],
  [
    (m) => m.includes('teacher') && m.includes('not found'),
    'Data pegawai tidak ditemukan.',
  ],

  [
    (m) => m.includes('position') && m.includes('already assigned'),
    'Jabatan ini sudah ditambahkan pada pegawai tersebut di tanggal yang sama.',
  ],
  [
    (m) => m.includes('position') && m.includes('no longer active'),
    'Jabatan tersebut sudah tidak aktif dan tidak bisa ditambahkan.',
  ],
  [
    (m) => m.includes('position') && m.includes('still in use'),
    'Jabatan tidak bisa dihapus karena masih digunakan oleh pegawai.',
  ],
  [
    (m) => m.includes('position') && m.includes('already taken'),
    'Nama jabatan tersebut sudah terdaftar.',
  ],
  [
    (m) => m.includes('position') && m.includes('not found'),
    'Jabatan tidak ditemukan.',
  ],
  [
    (m) => m.includes('assignment') && m.includes('not found'),
    'Data penugasan jabatan tidak ditemukan.',
  ],

  [
    (m) => m.includes('occupation') && m.includes('already taken'),
    'Nama pekerjaan tersebut sudah terdaftar.',
  ],
  [
    (m) =>
      (m.includes('occupation') && m.includes('still in use')) ||
      (m.includes('occupation') && m.includes('cannot be deleted')),
    'Pekerjaan tidak bisa dihapus karena masih digunakan oleh data orang tua/wali.',
  ],
  [
    (m) =>
      m.includes('occupation') &&
      m.includes('inactive') &&
      m.includes('cannot be assigned'),
    'Pekerjaan tersebut sudah tidak aktif dan tidak bisa digunakan.',
  ],
  [
    (m) => m.includes('occupation') && m.includes('not found'),
    'Data pekerjaan tidak ditemukan.',
  ],

  [
    (m) => m.includes('platform') && m.includes('already exists'),
    'Platform dengan nama tersebut sudah terdaftar.',
  ],
  [
    (m) =>
      m.includes('cannot delete platform') ||
      (m.includes('platform') && m.includes('still in use')),
    'Platform tidak bisa dihapus karena masih digunakan oleh institusi atau profil.',
  ],
  [
    (m) => m.includes('platform') && m.includes('already linked'),
    'Platform ini sudah ditambahkan pada institusi ini.',
  ],
  [
    (m) => m.includes('platform') && m.includes('not found'),
    'Data platform tidak ditemukan.',
  ],

  [
    (m) => m.includes('nis') && !m.includes('nisn') && m.includes('already'),
    'NIS tersebut sudah terdaftar pada siswa lain.',
  ],
  [
    (m) => m.includes('nisn') && m.includes('already'),
    'NISN tersebut sudah terdaftar pada siswa lain.',
  ],
  [
    (m) => m.includes('already linked to the student'),
    'Orang tua/wali ini sudah terhubung dengan siswa.',
  ],
  [
    (m) => m.includes('student') && m.includes('not found'),
    'Data siswa tidak ditemukan.',
  ],

  [
    (m) =>
      m.includes('grade entry already exists') ||
      (m.includes('student') &&
        m.includes('class') &&
        m.includes('subject') &&
        m.includes('combination')),
    'Data nilai untuk kombinasi siswa, kelas, dan mata pelajaran ini sudah ada.',
  ],
  [
    (m) => m.includes('studentgrade') && m.includes('not found'),
    'Data nilai siswa tidak ditemukan.',
  ],

  [
    (m) => m.includes('parent') && m.includes('not found'),
    'Data orang tua/wali tidak ditemukan.',
  ],

  [
    (m) => m.includes('educational') && m.includes('not found'),
    'Data riwayat pendidikan tidak ditemukan.',
  ],
  [
    (m) => m.includes('education') && m.includes('not found'),
    'Data pendidikan tidak ditemukan.',
  ],

  [
    (m) => m.includes('achievement') && m.includes('not found'),
    'Data prestasi tidak ditemukan.',
  ],

  [
    (m) => m.includes('scholarship') && m.includes('not found'),
    'Data beasiswa tidak ditemukan.',
  ],

  [
    (m) => m.includes('rapor') && m.includes('not found'),
    'Data rapor tidak ditemukan.',
  ],

  [
    (m) => m.includes('nik') && m.includes('already'),
    'NIK tersebut sudah terdaftar pada pengguna lain.',
  ],
]
