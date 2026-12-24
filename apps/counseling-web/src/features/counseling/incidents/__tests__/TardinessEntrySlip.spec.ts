// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import TardinessEntrySlip from '../components/TardinessEntrySlip.vue'

describe('TardinessEntrySlip', () => {
  const originalPrint = Object.getOwnPropertyDescriptor(window, 'print')

  afterEach(() => {
    if (originalPrint) {
      Object.defineProperty(window, 'print', originalPrint)
    } else {
      Reflect.deleteProperty(window, 'print')
    }
    vi.restoreAllMocks()
  })

  it('renders madrasah header, student details, arrival time, reason, signature blocks, and print action', async () => {
    const printMock = vi.fn()
    Object.defineProperty(window, 'print', {
      value: printMock,
      configurable: true,
      writable: true,
    })

    const wrapper = mount(TardinessEntrySlip, {
      props: {
        incident: {
          studentNameSnapshot: 'Zaid Al-Ghazali',
          studentNisSnapshot: '241101',
          classroomNameSnapshot: 'VIII-A',
          occurredOn: '2026-12-08',
          occurredTime: '07:20:00',
          summary: 'Ban sepeda bocor di perjalanan',
          actionTaken: 'Teguran lisan dan masuk kelas',
          recordedByName: 'Ustadz Ahmad',
        },
        schoolProfile: { name: 'MTs Contoh' },
      },
    })

    const text = wrapper.text()
    expect(text).toContain('MTs Contoh')
    expect(text.toUpperCase()).toContain('SLIP IZIN MASUK KELAS')
    expect(text).toContain('Zaid Al-Ghazali')
    expect(text).toContain('241101')
    expect(text).toContain('VIII-A')
    expect(text).toContain('8 Desember 2026')
    expect(text).toContain('07.20')
    expect(text).toContain('Ban sepeda bocor di perjalanan')
    expect(text).toContain('Ustadz Ahmad')
    expect(text).toContain('Petugas Piket')
    expect(text).toContain('Guru Kelas')

    const printBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Cetak'))
    expect(printBtn).toBeDefined()
    await printBtn?.trigger('click')
    expect(printMock).toHaveBeenCalledTimes(1)

    wrapper.unmount()
  })
})
