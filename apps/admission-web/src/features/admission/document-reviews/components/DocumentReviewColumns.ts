import type { TableColumn } from '@mts241alikhlash/ui'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { ActionCell } from '@mts241alikhlash/ui'
import { h } from 'vue'
import { documentSummaryText } from '@/shared/format'
import type { DocumentReviewRowDto, DocumentReviewTab } from '../types'

interface BuildDocumentReviewColumnsOptions {
  tab: DocumentReviewTab
  onOpen: (applicationId: string) => void
}

export function buildDocumentReviewColumns(
  options: BuildDocumentReviewColumnsOptions,
): TableColumn<DocumentReviewRowDto>[] {
  return [
    {
      accessorKey: 'registrationNumber',
      header: 'No. Pendaftaran',
      meta: { align: 'center' },
    },
    {
      accessorKey: 'applicantName',
      header: 'Nama Pendaftar',
      meta: { align: 'left', strong: true },
    },
    {
      accessorKey: 'waveName',
      header: 'Gelombang',
      meta: { align: 'center' },
    },
    {
      id: 'documents',
      header: options.tab === 'revision' ? 'Catatan Perbaikan' : 'Berkas',
      meta:
        options.tab === 'revision'
          ? { align: 'left', mobileLabel: 'Catatan' }
          : {
              align: 'center',
              mobileLabel: 'Berkas',
              mobileValue: (row: DocumentReviewRowDto) =>
                documentSummaryText(row.summary),
            },
      cell: ({ row }) => {
        if (options.tab === 'revision') {
          return h('div', { class: 'min-w-0 space-y-0.5' }, [
            h(
              'p',
              { class: 'text-xs font-medium text-destructive' },
              `${row.original.summary.rejected} berkas ditolak`,
            ),
            row.original.revisionNote
              ? h(
                  'p',
                  {
                    class:
                      'max-w-md break-words line-clamp-2 text-xs text-muted-foreground',
                  },
                  row.original.revisionNote,
                )
              : null,
          ])
        }
        return h(
          'span',
          { class: 'text-xs text-muted-foreground' },
          documentSummaryText(row.original.summary),
        )
      },
    },
    {
      id: 'submittedAt',
      header: 'Dikirim',
      meta: { align: 'center' },
      cell: ({ row }) => formatDate(row.original.submittedAt),
    },
    {
      id: 'actions',
      header: 'Aksi',
      meta: { align: 'center' },
      enableSorting: false,
      cell: ({ row }) =>
        h(ActionCell, {
          viewLabel: options.tab === 'waiting' ? 'Periksa berkas' : 'Lihat',
          hideEdit: true,
          hideDelete: true,
          onView: () => options.onOpen(row.original.applicationId),
        }),
    },
  ]
}
