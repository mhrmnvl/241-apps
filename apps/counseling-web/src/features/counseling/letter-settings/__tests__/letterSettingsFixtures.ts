import type { components } from '@mts241alikhlash/counseling-api'

type LetterSettingsDto = components['schemas']['LetterSettingsDto']
export type LetterSignerDto = components['schemas']['LetterSignerDto']
type LetterCounterDto = components['schemas']['LetterCounterDto']

export const SAMPLE_SETTINGS: LetterSettingsDto = {
  id: 'set-1',
  institutionCode: 'MTs-241',
  academicYearCode: '26.27',
  numberPattern: '{seq}/{inst}/{code}/{romanMonth}/{year}',
  defaultCity: 'Garut',
  arabicInstitutionName: 'معهد الإخلاص الإسلامي',
  institutionTitle: 'MTS PERSIS 241 AL-IKHLASH',
  addressLines: 'Jl. Raya Al-Ikhlash No. 1, Garut',
  phone: '0262-123456',
  email: 'bk@mts241.sch.id',
  accreditationBar: 'Terakreditasi A',
  closingMottoArabic: 'والسلام عليكم ورحمة الله وبركاته',
  logoAttachmentId: null,
  stampAttachmentId: null,
  logoAttachment: null,
  stampAttachment: null,
  updatedByUserId: null,
  updatedAt: '2026-12-08T00:00:00Z',
}

export const FIRST_SIGNER: LetterSignerDto = {
  id: 'sig-1',
  employeeId: 'emp-1',
  userId: 'usr-1',
  name: 'H. Rahmat Hidayat, M.Pd.',
  title: 'Kepala Madrasah',
  nip: '197801012005011001',
  roleSlot: 'PRINCIPAL',
  signatureAttachmentId: null,
  signatureAttachment: null,
  isDefault: true,
  isActive: true,
  createdAt: '2026-12-08T00:00:00Z',
  updatedAt: '2026-12-08T00:00:00Z',
}

export const SAMPLE_SIGNERS: LetterSignerDto[] = [FIRST_SIGNER]

export const SAMPLE_COUNTERS: LetterCounterDto[] = [
  {
    letterType: 'PARENT_SUMMONS',
    code: 'PO',
    scope: 'LETTER:PARENT_SUMMONS',
    year: 2026,
    lastNumber: 12,
    maxIssuedSequence: 12,
  },
  {
    letterType: 'WARNING_LETTER',
    code: 'SP',
    scope: 'LETTER:WARNING_LETTER',
    year: 2026,
    lastNumber: 5,
    maxIssuedSequence: 5,
  },
  {
    letterType: 'STATEMENT_LETTER',
    code: 'PS',
    scope: 'LETTER:STATEMENT_LETTER',
    year: 2026,
    lastNumber: 3,
    maxIssuedSequence: 3,
  },
  {
    letterType: 'DISPENSATION',
    code: 'SDIS',
    scope: 'LETTER:DISPENSATION',
    year: 2026,
    lastNumber: 8,
    maxIssuedSequence: 8,
  },
  {
    letterType: 'ATTENDANCE_NOTICE',
    code: 'SPEM',
    scope: 'LETTER:ATTENDANCE_NOTICE',
    year: 2026,
    lastNumber: 0,
    maxIssuedSequence: 0,
  },
]
