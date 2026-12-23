import type { ErrorMapping } from './error-handler'

export const academicErrors: ErrorMapping[] = [
  [
    (m) =>
      m.startsWith('invalid excel file') ||
      m === 'failed to read excel worksheet',
    'Berkas Excel tidak dapat dibaca. Unggah berkas .xlsx yang valid.',
  ],
  [
    (m) => m.startsWith('no active academic year'),
    'Belum ada tahun ajaran aktif. Aktifkan tahun ajaran dahulu.',
  ],
  [
    (m) => m.includes('duplicate students in the'),
    'Ada siswa yang dipilih lebih dari sekali.',
  ],
  [
    (m) => m.includes('semester') && m.includes('already exists'),
    'Semester tersebut sudah terdaftar pada tahun ajaran yang dipilih.',
  ],
  [
    (m) => m.includes('semester') && m.includes('not found'),
    'Data semester tidak ditemukan.',
  ],

  [
    (m) => m.includes('academic year') && m.includes('already exists'),
    'Tahun ajaran dengan nama tersebut sudah terdaftar.',
  ],
  [
    (m) => m.includes('academic year') && m.includes('not found'),
    'Data tahun ajaran tidak ditemukan.',
  ],

  [
    (m) =>
      (m.includes('curriculum') || m.includes('curricula')) &&
      m.includes('already exists'),
    'Kurikulum dengan nama tersebut sudah terdaftar pada tahun ajaran yang dipilih.',
  ],
  [
    (m) =>
      (m.includes('curriculum') || m.includes('curricula')) &&
      m.includes('not found'),
    'Data kurikulum tidak ditemukan.',
  ],

  [
    (m) => m.includes('class') && m.includes('already exists in this grade'),
    'Kelas dengan nama tersebut sudah terdaftar pada tingkat yang dipilih.',
  ],
  [
    (m) => m.includes('is not a teacher'),
    'Wali kelas tidak ditemukan atau pengguna tersebut bukan guru.',
  ],
  [
    (m) => m.includes('class') && m.includes('not found'),
    'Data kelas tidak ditemukan.',
  ],

  [
    (m) => m.includes('already has a supervisor'),
    'Kelas ini sudah memiliki wali kelas untuk semester yang dipilih.',
  ],
  [
    (m) => m.includes('classsupervisor') && m.includes('not found'),
    'Data wali kelas tidak ditemukan.',
  ],

  [
    (m) => m.includes('already enrolled in a class for this semester'),
    'Siswa sudah terdaftar di kelas lain untuk semester ini.',
  ],
  [
    (m) => m.includes('already enrolled in this semester'),
    'Siswa sudah terdaftar di semester ini.',
  ],
  [
    (m) => m.includes('classenrollment') && m.includes('not found'),
    'Data pendaftaran kelas tidak ditemukan.',
  ],
  [
    (m) => m.includes('studentenrollment') && m.includes('not found'),
    'Data pendaftaran kelas tidak ditemukan.',
  ],

  [
    (m) =>
      m.includes('subject') && m.includes('teacher') && m.includes('already'),
    'Guru tersebut sudah ditugaskan pada mata pelajaran ini.',
  ],
  [
    (m) => m.includes('subject') && m.includes('already exists'),
    'Mata pelajaran dengan nama tersebut sudah terdaftar.',
  ],
  [
    (m) => m.includes('subject') && m.includes('not found'),
    'Data mata pelajaran tidak ditemukan.',
  ],

  [
    (m) => m.includes('triplet') && m.includes('already'),
    'Kombinasi guru, mata pelajaran, dan kelas ini sudah terdaftar.',
  ],
  [
    (m) => m.includes('subjectteacher') && m.includes('not found'),
    'Data penugasan guru mapel tidak ditemukan.',
  ],

  [
    (m) =>
      m.includes('time slot') &&
      m.includes('order') &&
      m.includes('already exists'),
    'Urutan jam pelajaran tersebut sudah ada.',
  ],
  [
    (m) => m.includes('timeslot') && m.includes('still used'),
    'Jam pelajaran tidak bisa dihapus karena masih digunakan pada jadwal pelajaran.',
  ],
  [
    (m) => m.includes('time slot') && m.includes('cannot be assigned a lesson'),
    'Jam pelajaran ini bertipe istirahat/upacara dan tidak bisa diisi mata pelajaran.',
  ],
  [
    (m) => m.includes('timeslot') && m.includes('not found'),
    'Data jam pelajaran tidak ditemukan.',
  ],

  [
    (m) => m.includes('lesson') && m.includes('not found'),
    'Data jadwal pelajaran tidak ditemukan.',
  ],

  [
    (m) => m.includes('academic calendar') && m.includes('not found'),
    'Data kegiatan kalender tidak ditemukan.',
  ],
  [
    (m) => m.includes('end date must be'),
    'Tanggal selesai harus sama dengan atau setelah tanggal mulai.',
  ],
  [
    (m) =>
      m.includes('menumpuk') ||
      m.includes('sudah memiliki kegiatan') ||
      m.includes('bertepatan dengan hari libur') ||
      m.includes('menetapkan hari libur') ||
      m.includes('sudah ada pelajaran pada jam tersebut') ||
      m.includes('sudah mengajar pada jam tersebut'),
    '__PASSTHROUGH__',
  ],

  [
    (m) => m.includes('announcement') && m.includes('not found'),
    'Data pengumuman tidak ditemukan.',
  ],

  [
    (m) => m.includes('event') && m.includes('not found'),
    'Data acara tidak ditemukan.',
  ],

  [
    (m) =>
      (m.includes('school unit') || m.includes('institution')) &&
      m.includes('has not been set up'),
    'Data kelembagaan belum diatur. Silakan lengkapi pengaturan terlebih dahulu.',
  ],
  [
    (m) =>
      (m.includes('school unit address') ||
        m.includes('institution address')) &&
      m.includes('has not been set'),
    'Alamat lembaga belum diatur.',
  ],
]
