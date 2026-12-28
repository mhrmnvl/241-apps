import type { TableColumn } from '@mts241alikhlash/ui'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { ActionCell } from '@mts241alikhlash/ui'
import { Badge, type BadgeVariants } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { gradeText as formatGrade } from '@mts241alikhlash/web-shared/utils/grade'
import { h } from 'vue'
import { jakartaDaysUntil } from '@/shared/format'
import type {
  LateDocumentRowDto,
  LateDocumentStatus,
  LateDocumentStatusFilter,
  LateDocumentUrgency,
} from '../types'

type BadgeVariant = NonNullable<BadgeVariants['variant']>

export const STATUS_LABELS: Record<LateDocumentStatus, string> = {
  MISSING: 'Belum diunggah',
  PENDING: 'Menunggu pemeriksaan',
  REJECTED: 'Ditolak',
  APPROVED: 'Lengkap',
}

export const STATUS_FILTER_LABELS: Record<LateDocumentStatusFilter, string> = {
  OPEN: 'Belum lengkap',
  ...STATUS_LABELS,
}

const URGENCY_TEXT_CLASS: Record<LateDocumentUrgency, string> = {
  ON_TIME: '',
  LATE: 'text-warning',
  OVERDUE: 'text-destructive',
}

const BADGE_URGENCY_CLASS: Record<LateDocumentUrgency, string> = {
  ON_TIME: '',
  LATE: 'border-warning text-warning',
  OVERDUE: '',
}

function stateVariant(row: LateDocumentRowDto): BadgeVariant {
  if (row.status === 'APPROVED') return 'default'
  return row.urgency === 'OVERDUE' ? 'destructive' : 'outline'
}

function applicantSubtitle(row: LateDocumentRowDto): string {
  const grade = row.gradeLevel
    ? ` · Tingkat ${formatGrade(String(row.gradeLevel))}`
    : ''
  return `${row.registrationNumber} · ${row.waveName}${grade}`
}

function limitNote(row: LateDocumentRowDto): string | null {
  if (!row.limitDate) return null
  const days = jakartaDaysUntil(row.limitDate)
  if (days > 0) return `${days} hari lagi`
  if (days === 0) return 'hari ini'
  return `lewat ${-days} hari`
}

interface BuildLateDocumentColumnsOptions {
  canUpload: boolean
  canVerify: boolean
  onOpenFile: (row: LateDocumentRowDto) => void
  onUpload: (row: LateDocumentRowDto) => void
  onDecide: (row: LateDocumentRowDto) => void
}

export function buildLateDocumentColumns(
  options: BuildLateDocumentColumnsOptions,
): TableColumn<LateDocumentRowDto>[] {
  const canUploadRow = (row: LateDocumentRowDto) =>
    options.canUpload && (row.status === 'MISSING' || row.status === 'REJECTED')
  const canDecideRow = (row: LateDocumentRowDto) =>
    options.canVerify && row.status === 'PENDING'

  return [
    {
      id: 'applicant',
      header: 'Pendaftar',
      meta: { align: 'left', strong: true },
      cell: ({ row }) =>
        h('div', { class: 'min-w-0' }, [
          h('p', row.original.applicantName),
          h(
            'p',
            { class: 'text-xs text-muted-foreground' },
            applicantSubtitle(row.original),
          ),
        ]),
    },
    {
      id: 'document',
      header: 'Berkas',
      meta: { align: 'left' },
      cell: ({ row }) =>
        h('div', { class: 'min-w-0' }, [
          h('p', row.original.documentTypeName),
          row.original.note
            ? h(
                'p',
                { class: 'text-xs text-muted-foreground' },
                `Catatan: ${row.original.note}`,
              )
            : null,
        ]),
    },
    {
      id: 'limit',
      header: 'Batas',
      meta: { align: 'center' },
      cell: ({ row }) =>
        row.original.limitDate
          ? h('div', { class: URGENCY_TEXT_CLASS[row.original.urgency] }, [
              h('p', formatDate(row.original.limitDate)),
              h('p', { class: 'text-xs' }, limitNote(row.original) ?? ''),
            ])
          : h(
              'p',
              { class: URGENCY_TEXT_CLASS[row.original.urgency] },
              row.original.urgency === 'OVERDUE' ? 'Lewat akhir semester' : '-',
            ),
    },
    {
      id: 'status',
      header: 'Status',
      meta: {
        align: 'center',
        mobileValue: (row: LateDocumentRowDto) => STATUS_LABELS[row.status],
      },
      cell: ({ row }) =>
        h(
          Badge,
          {
            variant: stateVariant(row.original),
            class: BADGE_URGENCY_CLASS[row.original.urgency],
          },
          () => STATUS_LABELS[row.original.status],
        ),
    },
    {
      id: 'actions',
      header: 'Aksi',
      meta: { align: 'center' },
      enableSorting: false,
      cell: ({ row }) => {
        const item = row.original
        const hasFile = Boolean(item.fileId)
        const allowDecide = canDecideRow(item)
        const allowUpload = canUploadRow(item)
        const count =
          Number(hasFile) + Number(allowDecide) + Number(allowUpload)
        if (count === 0) return null
        if (count === 1) {
          const [label, testId, run] = allowDecide
            ? ['Periksa', 'decide-btn', () => options.onDecide(item)]
            : allowUpload
              ? ['Unggah', 'upload-btn', () => options.onUpload(item)]
              : ['Lihat berkas', 'view-btn', () => options.onOpenFile(item)]
          return h(
            Button,
            {
              variant: 'outline',
              size: 'sm',
              'data-test': testId,
              onClick: run,
            },
            () => label,
          )
        }
        return h(ActionCell, {
          viewLabel: hasFile ? 'Lihat berkas' : undefined,
          manageLabel: allowDecide ? 'Periksa' : undefined,
          editLabel: allowUpload ? 'Unggah' : undefined,
          hideEdit: !allowUpload,
          hideDelete: true,
          onView: () => options.onOpenFile(item),
          onManage: () => options.onDecide(item),
          onEdit: () => options.onUpload(item),
        })
      },
    },
  ]
}
