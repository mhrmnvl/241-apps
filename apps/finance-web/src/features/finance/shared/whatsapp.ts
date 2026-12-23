import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'

export interface ArrearsWhatsAppLine {
  label: string
  remainingAmount: number
}

export interface ArrearsWhatsAppInput {
  payerName: string
  payerCode: string
  groupLabel?: string | null
  openBillCount: number
  overdueAmount: number
  totalRemaining: number
  items?: readonly ArrearsWhatsAppLine[]
}

function normalizeWhatsAppPhone(phone: string | null | undefined): string {
  if (!phone) return ''
  const digits = phone.replace(/\D/g, '')
  if (!digits) return ''
  if (digits.startsWith('0')) return `62${digits.slice(1)}`
  return digits
}

export function buildArrearsWhatsAppMessage(
  input: ArrearsWhatsAppInput,
): string {
  const identityParts = [input.payerCode, input.groupLabel].filter(Boolean)
  const headerName =
    identityParts.length > 0
      ? `${input.payerName} (${identityParts.join(' · ')})`
      : input.payerName

  const lines: string[] = [
    'Assalamu’alaikum Wr. Wb.',
    'Informasi tagihan keuangan MTs Persis 241 Al-Ikhlash:',
    '',
    `Santri: ${headerName}`,
    `Tagihan terbuka: ${input.openBillCount} tagihan`,
  ]

  if (input.overdueAmount > 0) {
    lines.push(`Lewat jatuh tempo: ${formatRupiah(input.overdueAmount)}`)
  }
  lines.push(`Total sisa tagihan: ${formatRupiah(input.totalRemaining)}`)

  if (input.items && input.items.length > 0) {
    lines.push('', 'Rincian:')
    for (const item of input.items.slice(0, 10)) {
      lines.push(`- ${item.label}: ${formatRupiah(item.remainingAmount)}`)
    }
    if (input.items.length > 10) {
      lines.push(`- ...dan ${input.items.length - 10} tagihan lainnya`)
    }
  }

  lines.push('', 'Terima kasih. Wassalamu’alaikum Wr. Wb.')
  return lines.join('\n')
}

export function buildArrearsWhatsAppUrl(
  input: ArrearsWhatsAppInput,
  phone?: string | null,
): string {
  const message = buildArrearsWhatsAppMessage(input)
  const normalizedPhone = normalizeWhatsAppPhone(phone)
  return `https://wa.me/${normalizedPhone}?text=${encodeURIComponent(message)}`
}
