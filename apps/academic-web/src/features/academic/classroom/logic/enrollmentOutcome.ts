import type { EnrollmentStatus } from '../types'

export interface EnrollmentOutcome {
  label: string
  variant: 'default' | 'secondary' | 'destructive' | 'outline'
  noteIsAReason: boolean
}

const OUTCOMES: Record<EnrollmentStatus, EnrollmentOutcome> = {
  ACTIVE: {
    label: 'Sedang Berjalan',
    variant: 'outline',
    noteIsAReason: false,
  },
  PROMOTED: { label: 'Naik Kelas', variant: 'default', noteIsAReason: false },
  REPEATED: {
    label: 'Tinggal Kelas',
    variant: 'destructive',
    noteIsAReason: true,
  },
  TRANSFERRED: {
    label: 'Pindah Kelas',
    variant: 'secondary',
    noteIsAReason: false,
  },
  DROPPED: { label: 'Keluar', variant: 'destructive', noteIsAReason: true },
  GRADUATED: { label: 'Lulus', variant: 'secondary', noteIsAReason: false },
}

function isEnrollmentStatus(value: string): value is EnrollmentStatus {
  return value in OUTCOMES
}

export function enrollmentOutcome(status: string): EnrollmentOutcome {
  if (isEnrollmentStatus(status)) return OUTCOMES[status]
  return {
    label: status,
    variant: 'outline',
    noteIsAReason: false,
  }
}
