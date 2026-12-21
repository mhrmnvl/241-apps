// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import PaymentReasonDialog from './PaymentReasonDialog.vue'

const passthrough = { template: '<div><slot /></div>' }

const sampleRow = {
  applicationId: 'app-1',
  applicantName: 'Siti Rahma',
  registrationNumber: 'PPDB-2026-0001',
  waveName: 'Gelombang 1',
  amount: 150000,
  bankName: 'BSI',
  senderAccountName: 'Budi',
  transferDate: '2026-05-10',
  status: 'PENDING' as const,
  applicationStatus: 'VERIFIED' as const,
  paymentId: 'pay-1',
  proofUploadedByStaff: false,
  updatedAt: '2026-05-10T00:00:00Z',
  waveId: 'wave-1',
  fileId: 'f-1',
  fileName: 'bukti.jpg',
  fileMimeType: 'image/jpeg',
  bankAccountLabel: 'BSI 123',
  verifiedAt: null,
  note: null,
  createdAt: '2026-05-10T00:00:00Z',
}

function mountDialog() {
  return mount(PaymentReasonDialog, {
    props: { kind: 'reject', row: sampleRow, acting: false },
    global: {
      stubs: {
        Dialog: passthrough,
        DialogContent: passthrough,
        DialogHeader: passthrough,
        DialogTitle: passthrough,
        DialogDescription: passthrough,
        DialogBody: passthrough,
        DialogFooter: passthrough,
      },
    },
  })
}

describe('PaymentReasonDialog', () => {
  it('blocks empty submit via Zod schema and emits trimmed reason when valid', async () => {
    const wrapper = mountDialog()
    await flushPromises()

    await wrapper.get('form').trigger('submit')
    await flushPromises()
    expect(wrapper.text()).toContain('Alasan wajib diisi.')
    expect(wrapper.emitted('confirm')).toBeUndefined()

    await wrapper.get('textarea').setValue('  Bukti transfer buram  ')
    await wrapper.get('form').trigger('submit')
    await flushPromises()
    expect(wrapper.emitted('confirm')).toEqual([['Bukti transfer buram']])
    wrapper.unmount()
  })
})
