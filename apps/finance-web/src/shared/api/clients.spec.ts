// @vitest-environment happy-dom
import { describe, expect, it } from 'vitest'
import {
  createTransferConfirmationFormData,
  financeClient,
  identityClient,
  uploadProofFormData,
} from './clients'

describe('shared service clients', () => {
  it('exposes typed HTTP methods for finance and identity clients', () => {
    expect(typeof financeClient.GET).toBe('function')
    expect(typeof financeClient.POST).toBe('function')
    expect(typeof identityClient.GET).toBe('function')
    expect(typeof identityClient.POST).toBe('function')
  })

  it('serializes proof file into FormData cleanly', () => {
    const file = new File(['hello'], 'bukti.pdf', { type: 'application/pdf' })
    const serialized = uploadProofFormData(file)
    expect(serialized.body).toEqual({ file: 'bukti.pdf' })
    const formData = serialized.bodySerializer()
    expect(formData.get('file')).toBe(file)
  })

  it('serializes transfer confirmation multipart payload with billId, billItemId, amount JSON items and optional note', () => {
    const file = new File(['img'], 'transfer.jpg', { type: 'image/jpeg' })
    const serialized = createTransferConfirmationFormData({
      targetCashAccountId: 'bank-1',
      transferDate: '2026-12-12',
      items: [{ billId: 'bill-1', billItemId: 'bi-1', amount: 150000 }],
      note: 'Transfer SPP Desember',
      file,
    })

    const expectedItemsJson = JSON.stringify([
      { billId: 'bill-1', billItemId: 'bi-1', amount: 150000 },
    ])
    expect(serialized.body).toEqual({
      targetCashAccountId: 'bank-1',
      transferDate: '2026-12-12',
      items: expectedItemsJson,
      note: 'Transfer SPP Desember',
      file: 'transfer.jpg',
    })
    const formData = serialized.bodySerializer()
    expect(formData.get('targetCashAccountId')).toBe('bank-1')
    expect(formData.get('transferDate')).toBe('2026-12-12')
    expect(formData.get('items')).toBe(expectedItemsJson)
    expect(formData.get('note')).toBe('Transfer SPP Desember')
    expect(formData.get('file')).toBe(file)
  })
})
