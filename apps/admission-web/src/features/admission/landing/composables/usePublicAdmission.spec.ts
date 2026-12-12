// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createTestPlugins } from '@/test/testUtils'
import * as landingPublicApi from '../api/landingPublicApi'
import { usePublicAdmission } from './usePublicAdmission'

describe('usePublicAdmission', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  it('fetches active waves, document types, and active downloads via Vue Query', async () => {
    vi.spyOn(landingPublicApi, 'getActiveWaves').mockResolvedValue({
      waves: [
        {
          id: 'w-1',
          code: 'G1',
          name: 'Gelombang 1',
          startDate: '2026-01-01',
          endDate: '2026-12-31',
          quota: 100,
          registrationFee: 150000,
          remainingQuota: 40,
          academicYear: '2026/2027',
        },
      ],
      documentTypes: [
        {
          id: 'dt-1',
          code: 'KK',
          name: 'Kartu Keluarga',
          requirement: 'REQUIRED',
          isRequired: true,
          isActive: true,
          sortOrder: 0,
          lateDueMonths: null,
        },
      ],
    })
    vi.spyOn(landingPublicApi, 'getActiveDownloads').mockResolvedValue([
      {
        id: 'dl-1',
        title: 'Brosur PPDB',
        description: 'Panduan lengkap',
        fileName: 'brosur.pdf',
        sizeBytes: 204800,
      },
    ])

    const { plugins } = createTestPlugins()
    const holder: { api?: ReturnType<typeof usePublicAdmission> } = {}
    const wrapper = mount(
      defineComponent({
        setup() {
          holder.api = usePublicAdmission()
          return {}
        },
        template: '<div />',
      }),
      { global: { plugins } },
    )

    await flushPromises()
    expect(holder.api?.waves.value).toHaveLength(1)
    expect(holder.api?.waves.value[0]?.registrationFee).toBe(150000)
    expect(holder.api?.documentTypes.value[0]?.name).toBe('Kartu Keluarga')
    expect(holder.api?.downloads.value[0]?.title).toBe('Brosur PPDB')
    wrapper.unmount()
  })
})
