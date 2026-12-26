// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { toast } from 'vue-sonner'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const clientMocks = vi.hoisted(() => ({
  financeGet: vi.fn(),
  identityGet: vi.fn(),
}))

vi.mock('vue-sonner', () => ({ toast: { error: vi.fn() } }))

vi.mock('@/shared/api/clients', () => ({
  financeClient: { GET: clientMocks.financeGet },
  identityClient: { GET: clientMocks.identityGet },
}))

import { usePrintReport } from '../composables/usePrintReport'
import ReportPrintHeader from './ReportPrintHeader.vue'

function mountHeader(props: {
  title: string
  subtitle?: string
  fundLabel?: string
}) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(ReportPrintHeader, {
    props,
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
    },
  })
}

describe('ReportPrintHeader & usePrintReport', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    document.body.className = ''
  })

  afterEach(() => {
    document.body.className = ''
  })

  it('fetches SchoolUnit letterhead from identityClient and renders kop details', async () => {
    clientMocks.identityGet.mockResolvedValue({
      data: {
        data: {
          name: 'MTs Persis 241 Al-Ikhlash',
          address: 'Jl. Pendidikan No. 241, Garut',
          npsn: '20277777',
          nsm: '121232050001',
        },
      },
      response: new Response(null, { status: 200 }),
    })

    const wrapper = mountHeader({
      title: 'Laporan Buku Kas Umum',
      subtitle: 'Periode 01 Des 2026 s.d. 31 Des 2026',
    })
    await flushPromises()

    expect(clientMocks.identityGet).toHaveBeenCalledWith(
      '/school-units/letterhead',
    )
    expect(wrapper.text()).toContain('MTs Persis 241 Al-Ikhlash')
    expect(wrapper.text()).toContain('Jl. Pendidikan No. 241, Garut')
    expect(wrapper.text()).toContain('121232050001')
    expect(wrapper.text()).toContain('20277777')
    expect(wrapper.text()).toContain('Laporan Buku Kas Umum')
    expect(wrapper.text()).toContain('Periode 01 Des 2026 s.d. 31 Des 2026')
    wrapper.unmount()
  })

  it('prints no typed school name when the letterhead cannot be read', async () => {
    clientMocks.identityGet.mockRejectedValue(new Error('Not Found'))

    const wrapper = mountHeader({
      title: 'Laporan Neraca ISAK 35',
    })
    await flushPromises()

    expect(wrapper.text()).not.toContain('MTs')
    expect(wrapper.text()).toContain('Laporan Neraca ISAK 35')
    expect(toast.error).toHaveBeenCalledWith(
      'Kop laporan gagal dimuat. Muat ulang halaman sebelum mencetak.',
    )
    wrapper.unmount()
  })

  it('toggles printing-report class on body and cleans up afterprint listener', async () => {
    let classDuringPrint = false
    const originalPrint = window.print
    const printSpy = vi.fn(() => {
      classDuringPrint = document.body.classList.contains('printing-report')
    })
    window.print = printSpy
    const removeListenerSpy = vi.spyOn(window, 'removeEventListener')

    const Harness = defineComponent({
      setup() {
        const { printReport } = usePrintReport()
        return { printReport }
      },
      template: '<button type="button" @click="printReport">Print</button>',
    })

    const wrapper = mount(Harness)
    await wrapper.get('button').trigger('click')

    expect(printSpy).toHaveBeenCalledTimes(1)
    expect(classDuringPrint).toBe(true)
    expect(document.body.classList.contains('printing-report')).toBe(true)

    window.dispatchEvent(new Event('afterprint'))
    expect(document.body.classList.contains('printing-report')).toBe(false)
    expect(removeListenerSpy).toHaveBeenCalledWith(
      'afterprint',
      expect.any(Function),
    )

    wrapper.unmount()
    window.print = originalPrint
    removeListenerSpy.mockRestore()
  })

  it('cleans up printing-report body class immediately when window.print is unavailable', async () => {
    const originalPrint = window.print
    Object.defineProperty(window, 'print', {
      value: undefined,
      configurable: true,
      writable: true,
    })
    const removeListenerSpy = vi.spyOn(window, 'removeEventListener')

    const Harness = defineComponent({
      setup() {
        const { printReport } = usePrintReport()
        return { printReport }
      },
      template: '<button type="button" @click="printReport">Print</button>',
    })

    const wrapper = mount(Harness)
    await wrapper.get('button').trigger('click')

    expect(document.body.classList.contains('printing-report')).toBe(false)
    expect(removeListenerSpy).toHaveBeenCalledWith(
      'afterprint',
      expect.any(Function),
    )

    wrapper.unmount()
    Object.defineProperty(window, 'print', {
      value: originalPrint,
      configurable: true,
      writable: true,
    })
    removeListenerSpy.mockRestore()
  })
})
