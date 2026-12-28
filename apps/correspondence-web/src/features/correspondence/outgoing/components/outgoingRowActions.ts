import type { Component } from 'vue'
import { Ban, Copy, Download, Printer, Send, Upload } from '@lucide/vue'
import type { ActionQuestion } from '@mts241alikhlash/ui'
import type { OutgoingLetter } from '../types'

export interface OutgoingRowActionItem {
  label: string
  icon?: Component
  destructive?: boolean
  question?: ActionQuestion
  onClick: () => void
}

export interface OutgoingRowActionHandlers {
  canCreate: boolean
  canUpdate: boolean
  canVoid: boolean
  onPrint: (letter: OutgoingLetter) => void
  onIssue: (letter: OutgoingLetter) => void
  onDownloadArchive: (letter: OutgoingLetter) => void
  onUploadScan: (letter: OutgoingLetter) => void
  onDuplicate: (letter: OutgoingLetter) => void
  onVoid: (letter: OutgoingLetter) => void
}

export function buildOutgoingRowActions(
  row: OutgoingLetter,
  handlers: OutgoingRowActionHandlers,
): OutgoingRowActionItem[] {
  const items: OutgoingRowActionItem[] = []

  if (row.mode !== 'RESERVED_ONLY') {
    items.push({
      label: 'Pratinjau / Cetak A4',
      icon: Printer,
      onClick: () => handlers.onPrint(row),
    })
  }

  if (
    handlers.canCreate &&
    row.mode !== 'RESERVED_ONLY' &&
    (row.status === 'DRAFT' || row.status === 'RESERVED')
  ) {
    items.push({
      label: 'Terbitkan',
      icon: Send,
      question: {
        title: 'Terbitkan Surat?',
        description:
          'Surat mendapat nomor resmi dan isinya dikunci. Setelah terbit, surat hanya bisa dibatalkan.',
      },
      onClick: () => handlers.onIssue(row),
    })
  }

  if (row.archiveFileStorageKey) {
    items.push({
      label: 'Unduh Arsip Scan',
      icon: Download,
      onClick: () => handlers.onDownloadArchive(row),
    })
  }

  if (handlers.canUpdate && row.status !== 'VOIDED') {
    items.push({
      label: row.archiveFileStorageKey
        ? 'Ganti Berkas Scan'
        : 'Unggah Berkas Scan',
      icon: Upload,
      onClick: () => handlers.onUploadScan(row),
    })
  }

  if (handlers.canCreate) {
    items.push({
      label: 'Duplikat ke Draf',
      icon: Copy,
      onClick: () => handlers.onDuplicate(row),
    })
  }

  if (
    handlers.canVoid &&
    (row.status === 'RESERVED' || row.status === 'ISSUED')
  ) {
    items.push({
      label: 'Batalkan',
      icon: Ban,
      destructive: true,
      onClick: () => handlers.onVoid(row),
    })
  }

  return items
}
