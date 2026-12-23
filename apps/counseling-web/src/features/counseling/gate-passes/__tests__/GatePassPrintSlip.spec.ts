// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import type { components } from '@mts241alikhlash/counseling-api'
import GatePassPrintSlip from '../components/GatePassPrintSlip.vue'

type GatePassDto = components['schemas']['GatePassDto']

const SAMPLE_GATE_PASS: GatePassDto = {
  id: 'gp-1',
  passNumber: 'IZ-2026-0042',
  studentId: 'stu-1',
  studentUserId: 'usr-s1',
  studentNameSnapshot: 'Zaid Al-Ghazali',
  studentNisSnapshot: '241101',
  classroomId: 'cls-8a',
  classroomNameSnapshot: 'VIII-A',
  semesterId: 'sem-1',
  passDate: '2026-12-08',
  direction: 'EXIT_RETURN',
  reasonCategory: 'FAMILY',
  reason: 'Menghadiri walimatul khitan keluarga',
  departureTime: '09:15:00',
  expectedReturnTime: '14:00:00',
  actualReturnTime: '13:45:00',
  pickupPersonName: 'Bapak Hasan',
  pickupPersonRelation: 'Ayah',
  status: 'RETURNED',
  approvedByUserId: 'usr-1',
  approvedByName: 'Ustadz Ahmad',
  notes: 'Kembali tepat waktu',
  createdAt: '2026-12-08T02:15:00Z',
  updatedAt: '2026-12-08T06:45:00Z',
}

describe('GatePassPrintSlip', () => {
  const originalPrint = Object.getOwnPropertyDescriptor(window, 'print')

  afterEach(() => {
    if (originalPrint) {
      Object.defineProperty(window, 'print', originalPrint)
    } else {
      Reflect.deleteProperty(window, 'print')
    }
    vi.restoreAllMocks()
  })

  it('renders pass number, madrasah header, student, direction, times, pickup person, approver signature block, and triggers print', async () => {
    const printMock = vi.fn()
    Object.defineProperty(window, 'print', {
      value: printMock,
      configurable: true,
      writable: true,
    })

    const wrapper = mount(GatePassPrintSlip, {
      props: {
        gatePass: SAMPLE_GATE_PASS,
        schoolProfile: { name: 'MTs Persis 241 Al-Ikhlash' },
      },
    })

    const text = wrapper.text()
    expect(text).toContain('MTs Persis 241 Al-Ikhlash')
    expect(text).toContain('IZ-2026-0042')
    expect(text).toContain('Zaid Al-Ghazali')
    expect(text).toContain('241101')
    expect(text).toContain('VIII-A')
    expect(text).toContain('8 Desember 2026')
    expect(text).toContain('Izin Keluar & Kembali')
    expect(text).toContain('Keperluan Keluarga')
    expect(text).toContain('Menghadiri walimatul khitan keluarga')
    expect(text).toContain('09.15')
    expect(text).toContain('14.00')
    expect(text).toContain('13.45')
    expect(text).toContain('Bapak Hasan')
    expect(text).toContain('Ayah')
    expect(text).toContain('Ustadz Ahmad')
    expect(text).toContain('Petugas Pemberi Izin')

    const printBtn = wrapper.find('[data-testid="print-gate-pass-slip"]')
    expect(printBtn.exists()).toBe(true)
    await printBtn.trigger('click')
    expect(printMock).toHaveBeenCalledTimes(1)

    wrapper.unmount()
  })
})
