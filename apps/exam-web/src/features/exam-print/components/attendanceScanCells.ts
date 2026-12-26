import { h } from 'vue'
import { Download, Upload } from '@lucide/vue'
import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import type { AttendanceFile } from '../attendanceFileTypes'

export interface ScanActions<T> {
  scanOf: (row: T) => AttendanceFile | undefined
  onDownload: (file: AttendanceFile) => void
  onUpload?: (row: T) => void
}

const UPLOADED = 'Berkas terunggah'

export function scanColumn<T extends object>(
  options: ScanActions<T>,
): DataTableColumnDef<T> {
  return {
    id: 'scan',
    header: 'Hasil Pindai',
    meta: {
      align: 'center',
      mobileValue: (row: T) => (options.scanOf(row) ? UPLOADED : '-'),
    },
    cell: ({ row }) =>
      options.scanOf(row.original)
        ? h(Badge, { variant: 'secondary' }, () => UPLOADED)
        : '-',
  }
}

export function scanItems<T>(row: T, options: ScanActions<T>) {
  const file = options.scanOf(row)
  return [
    ...(options.onUpload
      ? [
          {
            label: file ? 'Ganti hasil pindai' : 'Unggah hasil pindai',
            icon: Upload,
            onClick: () => options.onUpload?.(row),
          },
        ]
      : []),
    ...(file
      ? [
          {
            label: 'Unduh hasil pindai',
            icon: Download,
            onClick: () => options.onDownload(file),
          },
        ]
      : []),
  ]
}
