import type { components } from '@mts241alikhlash/counseling-api'

type Schemas = components['schemas']

export type BadgeVariant =
  | 'default'
  | 'secondary'
  | 'destructive'
  | 'outline'
  | 'success'
  | 'warning'
  | 'info'

export const ETHICS_SEVERITY_LABELS: Record<Schemas['EthicsSeverity'], string> =
  {
    LIGHT: 'Ringan',
    MODERATE: 'Sedang',
    SEVERE: 'Berat',
  }

export const ETHICS_SEVERITY_VARIANTS: Record<
  Schemas['EthicsSeverity'],
  BadgeVariant
> = {
  LIGHT: 'secondary',
  MODERATE: 'warning',
  SEVERE: 'destructive',
}

export const INCIDENT_KIND_LABELS: Record<Schemas['IncidentKind'], string> = {
  VIOLATION: 'Pelanggaran',
  TARDINESS: 'Kesiangan',
}

export const INCIDENT_KIND_VARIANTS: Record<
  Schemas['IncidentKind'],
  BadgeVariant
> = {
  VIOLATION: 'warning',
  TARDINESS: 'info',
}

export const INCIDENT_STATUS_LABELS: Record<Schemas['IncidentStatus'], string> =
  {
    OPEN: 'Terbuka',
    FOLLOW_UP: 'Ditindaklanjuti',
    RESOLVED: 'Selesai',
  }

export const INCIDENT_STATUS_VARIANTS: Record<
  Schemas['IncidentStatus'],
  BadgeVariant
> = {
  OPEN: 'warning',
  FOLLOW_UP: 'info',
  RESOLVED: 'success',
}

export const CASE_CATEGORY_LABELS: Record<Schemas['CaseCategory'], string> = {
  PERSONAL: 'Pribadi',
  SOCIAL: 'Sosial',
  LEARNING: 'Belajar',
  WORSHIP_MORAL: 'Ibadah & Akhlak',
  DISCIPLINE: 'Kedisiplinan',
  CAREER: 'Karier & Lanjutan',
}

export const CASE_SOURCE_LABELS: Record<Schemas['CaseSource'], string> = {
  STUDENT_AFFAIRS: 'Kesantrian',
  COUNSELOR_INITIATIVE: 'Inisiatif Guru BK',
  HOMEROOM_REFERRAL: 'Rujukan Wali Kelas',
  PARENT_REQUEST: 'Permintaan Orang Tua',
  STUDENT_REQUEST: 'Permintaan Santri',
}

export const CASE_STATUS_LABELS: Record<Schemas['CaseStatus'], string> = {
  OPEN: 'Terbuka',
  IN_PROGRESS: 'Berjalan',
  MONITORING: 'Pemantauan',
  RESOLVED: 'Selesai',
  CLOSED: 'Ditutup',
}

export const CASE_STATUS_VARIANTS: Record<Schemas['CaseStatus'], BadgeVariant> =
  {
    OPEN: 'warning',
    IN_PROGRESS: 'info',
    MONITORING: 'secondary',
    RESOLVED: 'success',
    CLOSED: 'outline',
  }

export const SESSION_METHOD_LABELS: Record<Schemas['SessionMethod'], string> = {
  INDIVIDUAL: 'Konseling Individu',
  GROUP: 'Konseling Kelompok',
  MEDIATION: 'Mediasi',
  PARENT_CONSULTATION: 'Konsultasi Orang Tua',
  HOME_VISIT: 'Kunjungan Rumah',
}

export const LETTER_TYPE_LABELS: Record<Schemas['LetterType'], string> = {
  PARENT_SUMMONS: 'Panggilan Orang Tua',
  WARNING_LETTER: 'Surat Peringatan',
  STATEMENT_LETTER: 'Surat Pernyataan',
  DISPENSATION: 'Surat Dispensasi',
  ATTENDANCE_NOTICE: 'Pemberitahuan Kehadiran',
}

export const LETTER_STATUS_LABELS: Record<Schemas['LetterStatus'], string> = {
  DRAFT: 'Draf',
  ISSUED: 'Terbit',
  SIGNED_ARCHIVED: 'Arsip Tertandatangan',
  VOIDED: 'Dibatalkan',
}

export const LETTER_STATUS_VARIANTS: Record<
  Schemas['LetterStatus'],
  BadgeVariant
> = {
  DRAFT: 'secondary',
  ISSUED: 'info',
  SIGNED_ARCHIVED: 'success',
  VOIDED: 'destructive',
}

export const SIGNER_ROLE_SLOT_LABELS: Record<
  Schemas['SignerRoleSlot'],
  string
> = {
  PRINCIPAL: 'Kepala Madrasah',
  STUDENT_AFFAIRS: 'Wakamad Kesantrian',
  COUNSELOR: 'Guru BK',
  OTHER: 'Pejabat Lainnya',
}

export const GATE_PASS_DIRECTION_LABELS: Record<
  Schemas['GatePassDirection'],
  string
> = {
  EXIT_RETURN: 'Izin Keluar & Kembali',
  EXIT_EARLY: 'Izin Pulang Awal',
}

export const GATE_PASS_REASON_LABELS: Record<
  Schemas['GatePassReasonCategory'],
  string
> = {
  ILLNESS: 'Sakit',
  FAMILY: 'Keperluan Keluarga',
  COMPETITION: 'Lomba / Delegasi',
  SCHOOL_DUTY: 'Tugas Madrasah',
  OTHER: 'Lainnya',
}

export const GATE_PASS_STATUS_LABELS: Record<
  Schemas['GatePassStatus'],
  string
> = {
  OUT: 'Di Luar',
  RETURNED: 'Sudah Kembali',
  COMPLETED: 'Selesai',
  CANCELLED: 'Dibatalkan',
}

export const GATE_PASS_STATUS_VARIANTS: Record<
  Schemas['GatePassStatus'],
  BadgeVariant
> = {
  OUT: 'warning',
  RETURNED: 'success',
  COMPLETED: 'info',
  CANCELLED: 'secondary',
}

export const ACTIVITY_CATEGORY_LABELS: Record<
  Schemas['ActivityCategory'],
  string
> = {
  LDKS: 'LDKS',
  MABIT: 'Mabit',
  MATSAMA: 'MATSAMA',
  TAHFIDZ: 'Tahfidz',
  COMPETITION: 'Lomba / Olimpiade',
  SOCIAL: 'Bakti Sosial',
  OTHER: 'Lainnya',
}

export const ACTIVITY_STATUS_LABELS: Record<Schemas['ActivityStatus'], string> =
  {
    PLANNED: 'Direncanakan',
    ONGOING: 'Berlangsung',
    COMPLETED: 'Selesai',
    ARCHIVED: 'Diarsipkan',
  }

export const ACTIVITY_STATUS_VARIANTS: Record<
  Schemas['ActivityStatus'],
  BadgeVariant
> = {
  PLANNED: 'secondary',
  ONGOING: 'info',
  COMPLETED: 'success',
  ARCHIVED: 'outline',
}

export const ACTIVITY_DOC_TYPE_LABELS: Record<
  Schemas['ActivityDocType'],
  string
> = {
  PROPOSAL: 'Proposal',
  RUNDOWN: 'Susunan Acara',
  ATTENDANCE_LIST: 'Daftar Hadir',
  MATERIAL: 'Materi',
  RAB: 'RAB',
  LPJ: 'LPJ',
  PHOTO: 'Dokumentasi Foto',
  LETTER: 'Surat Terkait',
  OTHER: 'Lainnya',
}
