import type { AdmissionStatus } from './types'

export interface TimelineApplication {
  status: AdmissionStatus
  createdAt: string
  submittedAt?: string | null
  verifiedAt?: string | null
  verifiedByName?: string | null
  decidedAt?: string | null
  decidedByName?: string | null
  enrolledAt?: string | null
  revisionNote?: string | null
  decisionNote?: string | null
  nis?: string | null
}

export type TimelineState = 'done' | 'current' | 'warning' | 'rejected' | 'todo'

export interface TimelineEvent {
  key: string
  title: string
  description: string
  timestamp?: string | null
  actor?: string | null
  note?: string | null
  state: TimelineState
}

const VERIFIED_OR_LATER = new Set<AdmissionStatus>([
  'VERIFIED',
  'ACCEPTED',
  'ENROLLING',
  'ENROLLED',
])

const DECIDED_STATUSES = new Set<AdmissionStatus>([
  'ACCEPTED',
  'ENROLLING',
  'REJECTED',
  'ENROLLED',
])

function buildSubmissionEvent(app: TimelineApplication): TimelineEvent {
  if (app.status === 'DRAFT') {
    return {
      key: 'submitted',
      title: 'Pengiriman Formulir',
      description: 'Lengkapi data dan berkas lalu kirim formulir pendaftaran.',
      state: 'current',
    }
  }
  if (app.status === 'REVISION_NEEDED') {
    return {
      key: 'submitted',
      title: 'Perlu Perbaikan Berkas',
      description: 'Perbaiki bagian yang diminta panitia lalu kirim ulang.',
      timestamp: app.submittedAt,
      note: app.revisionNote ? `Catatan: ${app.revisionNote}` : null,
      state: 'warning',
    }
  }
  return {
    key: 'submitted',
    title: 'Formulir Dikirim',
    description: 'Data dan berkas pendaftaran telah diterima panitia.',
    timestamp: app.submittedAt,
    state: 'done',
  }
}

function buildVerificationEvent(app: TimelineApplication): TimelineEvent {
  if (VERIFIED_OR_LATER.has(app.status)) {
    return {
      key: 'verified',
      title: 'Berkas & Pembayaran Terverifikasi',
      description: 'Seluruh persyaratan pendaftaran telah diverifikasi.',
      timestamp: app.verifiedAt,
      actor: app.verifiedByName,
      state: 'done',
    }
  }
  if (app.status === 'REJECTED') {
    return {
      key: 'verified',
      title: 'Verifikasi Pendaftaran',
      description: 'Pendaftaran tidak dilanjutkan ke tahap berikutnya.',
      timestamp: app.verifiedAt,
      actor: app.verifiedByName,
      state: 'rejected',
    }
  }
  return {
    key: 'verified',
    title: 'Verifikasi Panitia',
    description: 'Panitia memeriksa berkas dan bukti pembayaran pendaftaran.',
    state: app.status === 'SUBMITTED' ? 'current' : 'todo',
  }
}

function buildDecisionEvent(app: TimelineApplication): TimelineEvent {
  if (app.status === 'REJECTED') {
    return {
      key: 'decided',
      title: 'Keputusan: Ditolak',
      description: 'Pendaftaran belum dapat diterima pada gelombang ini.',
      timestamp: app.decidedAt,
      actor: app.decidedByName,
      note: app.decisionNote,
      state: 'rejected',
    }
  }
  if (DECIDED_STATUSES.has(app.status)) {
    return {
      key: 'decided',
      title: 'Keputusan: Diterima',
      description: 'Selamat, calon santri dinyatakan diterima.',
      timestamp: app.decidedAt,
      actor: app.decidedByName,
      note: app.decisionNote,
      state: 'done',
    }
  }
  return {
    key: 'decided',
    title: 'Keputusan Penerimaan',
    description: 'Menunggu hasil seleksi dan keputusan panitia.',
    state: app.status === 'VERIFIED' ? 'current' : 'todo',
  }
}

function buildEnrollmentEvent(app: TimelineApplication): TimelineEvent {
  if (app.status === 'ENROLLED') {
    const nisInfo = app.nis
      ? `Terdaftar resmi sebagai santri dengan NIS ${app.nis}.`
      : 'Terdaftar resmi sebagai santri baru.'
    return {
      key: 'enrolled',
      title: 'Daftar Ulang Selesai',
      description: nisInfo,
      timestamp: app.enrolledAt,
      state: 'done',
    }
  }
  if (app.status === 'ENROLLING') {
    return {
      key: 'enrolled',
      title: 'Proses Daftar Ulang',
      description: 'Data santri sedang diproses ke sistem akademik.',
      state: 'current',
    }
  }
  return {
    key: 'enrolled',
    title: 'Daftar Ulang',
    description: 'Penetapan NIS dan aktivasi data santri baru.',
    state: app.status === 'ACCEPTED' ? 'current' : 'todo',
  }
}

export function buildTimelineEvents(app: TimelineApplication): TimelineEvent[] {
  const events: TimelineEvent[] = [
    {
      key: 'created',
      title: 'Akun & Formulir Dibuat',
      description: 'Pendaftaran PSB telah dimulai.',
      timestamp: app.createdAt,
      state: 'done',
    },
    buildSubmissionEvent(app),
    buildVerificationEvent(app),
    buildDecisionEvent(app),
  ]
  if (app.status !== 'REJECTED') {
    events.push(buildEnrollmentEvent(app))
  }
  return events
}
