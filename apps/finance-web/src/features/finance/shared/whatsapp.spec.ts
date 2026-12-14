import { describe, expect, it } from 'vitest'
import {
  buildArrearsWhatsAppMessage,
  buildArrearsWhatsAppUrl,
} from './whatsapp'

describe('whatsapp arrears helper', () => {
  it('formats arrears message with payer identity, overdue amount, total remaining, and item lines', () => {
    const message = buildArrearsWhatsAppMessage({
      payerName: 'Ahmad Zaki',
      payerCode: '241001',
      groupLabel: 'Kelas VII',
      openBillCount: 2,
      overdueAmount: 150000,
      totalRemaining: 450000,
      items: [
        { label: 'SPP November 2026', remainingAmount: 150000 },
        { label: 'Uang Gedung PPDB', remainingAmount: 300000 },
      ],
    })

    expect(message).toContain('MTs Persis 241 Al-Ikhlash')
    expect(message).toContain('Ahmad Zaki (241001 · Kelas VII)')
    expect(message).toContain('2 tagihan')
    expect(message).toContain('150.000')
    expect(message).toContain('450.000')
    expect(message).toContain('SPP November 2026')
    expect(message).toContain('Uang Gedung PPDB')
  })

  it('builds wa.me URL without phone and normalizes leading zero Indonesian phone numbers', () => {
    const base = {
      payerName: 'Ahmad Zaki',
      payerCode: '241001',
      openBillCount: 1,
      overdueAmount: 0,
      totalRemaining: 150000,
    }

    const noPhone = buildArrearsWhatsAppUrl(base)
    expect(noPhone.startsWith('https://wa.me/?text=')).toBe(true)

    const withLocalPhone = buildArrearsWhatsAppUrl(base, '0812-3456-7890')
    expect(withLocalPhone.startsWith('https://wa.me/6281234567890?text=')).toBe(
      true,
    )
  })
})
