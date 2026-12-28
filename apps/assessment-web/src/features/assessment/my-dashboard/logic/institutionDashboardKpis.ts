import {
  Calendar,
  ClipboardCheck,
  CloudUpload,
  FileText,
  School,
} from '@lucide/vue'
import type { Component } from 'vue'
import type { RdmPushStatusRowDto } from '@/features/assessment/rdm'
import type { InstitutionDashboard } from '../types'

export interface InstitutionRdmStats {
  total: number
  success: number
  ready: number
  failed: number
  notReady: number
}

export interface InstitutionKpiItem {
  key: string
  label: string
  value: string
  loading: boolean
  icon: Component
  iconClass: string
  routeName?: string
}

export function formatSemesterName(
  semester?: { name?: string | null; academicYearName?: string | null } | null,
): string {
  const term = semester?.name?.trim() ?? ''
  const year = semester?.academicYearName?.trim() ?? ''
  if (term && year && !term.includes(year)) return `${term} ${year}`
  return term || year || '-'
}

export function summarizeRdmStatus(
  rows?: RdmPushStatusRowDto[],
): InstitutionRdmStats | null {
  if (!rows) return null
  const count = (...statuses: RdmPushStatusRowDto['status'][]) =>
    rows.filter((row) => statuses.includes(row.status)).length
  return {
    total: rows.length,
    success: count('SUCCESS'),
    ready: count('READY'),
    failed: count('FAILED'),
    notReady: count('NOT_READY', 'SKIPPED'),
  }
}

export function buildInstitutionKpis(input: {
  data: InstitutionDashboard | null
  rdmStats: InstitutionRdmStats | null
  loading: boolean
  rdmLoading: boolean
  canOpenTeaching: boolean
  canOpenReportCard: boolean
  canPushRdm: boolean
}): InstitutionKpiItem[] {
  const completeness = input.data?.scoreCompleteness ?? []
  const filled = completeness.reduce((sum, row) => sum + row.filled, 0)
  const expected = completeness.reduce((sum, row) => sum + row.expected, 0)
  const overallPercent =
    expected === 0 ? null : Math.round((filled / expected) * 100)
  const pub = input.data?.examScores.published ?? null
  const unpub = input.data?.examScores.unpublished ?? null
  const totalReportCards = pub !== null && unpub !== null ? pub + unpub : null

  return [
    {
      key: 'semester',
      label: 'Semester Aktif',
      value: formatSemesterName(input.data?.semester),
      loading: input.loading,
      icon: Calendar,
      iconClass: 'bg-primary/10 text-primary',
    },
    {
      key: 'completeness',
      label: 'Kelengkapan Nilai',
      value: overallPercent === null ? '-' : `${overallPercent}%`,
      loading: input.loading,
      icon: ClipboardCheck,
      iconClass: 'bg-info-soft text-info',
      routeName: input.canOpenTeaching ? 'teaching-directory' : undefined,
    },
    {
      key: 'report-card',
      label: 'Rapor Terbit',
      value:
        pub !== null && totalReportCards !== null
          ? `${pub} / ${totalReportCards}`
          : '-',
      loading: input.loading,
      icon: FileText,
      iconClass: 'bg-success-soft text-success',
      routeName: input.canOpenReportCard ? 'homeroom-report-card' : undefined,
    },
    input.canPushRdm
      ? {
          key: 'rdm',
          label: 'Terkirim ke RDM',
          value: input.rdmStats
            ? `${input.rdmStats.success} / ${input.rdmStats.total}`
            : '-',
          loading: input.rdmLoading,
          icon: CloudUpload,
          iconClass: 'bg-warning-soft text-warning',
          routeName: 'rdm-push-all',
        }
      : {
          key: 'classes',
          label: 'Kelas Dinilai',
          value: `${completeness.length} kelas`,
          loading: input.loading,
          icon: School,
          iconClass: 'bg-warning-soft text-warning',
          routeName: input.canOpenTeaching ? 'teaching-directory' : undefined,
        },
  ]
}
