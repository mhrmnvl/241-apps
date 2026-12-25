// @vitest-environment happy-dom
import { defineComponent, h } from 'vue'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { components } from '@mts241alikhlash/counseling-api'
import { counselingClient } from '@/shared/api/clients'
import CaseIncidentsDialog from '../components/CaseIncidentsDialog.vue'

type IncidentDto = components['schemas']['IncidentDto']

const SAMPLE_INCIDENT: IncidentDto = {
  id: 'inc-1',
  kind: 'VIOLATION',
  studentId: 'stu-1',
  studentUserId: 'usr-s1',
  studentNameSnapshot: 'Ahmad Fauzan',
  studentNisSnapshot: '241001',
  classroomId: 'cls-1',
  classroomNameSnapshot: 'VIII-A',
  semesterId: 'sem-1',
  ethicsRuleId: null,
  ethicsRuleCode: null,
  ethicsRuleArticle: null,
  ethicsRuleTitle: null,
  occurredOn: '2026-12-08',
  occurredTime: null,
  severity: 'LIGHT',
  points: 5,
  summary: 'Terlambat apel pagi',
  location: null,
  actionTaken: null,
  status: 'OPEN',
  reportedByUserId: 'usr-1',
  reportedByName: 'Ustadz Ali',
  recordedByUserId: 'usr-1',
  recordedByName: 'Ustadz Ali',
  evidenceCount: 0,
  createdAt: '2026-12-08T00:00:00Z',
  updatedAt: '2026-12-08T00:00:00Z',
}

describe('CaseIncidentsDialog error handling', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('shows destructive alert with retry and disables save when fetching incidents fails', async () => {
    const getSpy = vi
      .spyOn(counselingClient, 'GET')
      .mockRejectedValueOnce(new Error('Server error'))
      .mockResolvedValueOnce({
        data: {
          statusCode: 200,
          message: 'Success',
          data: [SAMPLE_INCIDENT],
          meta: { total: 1, page: 1, limit: 100 },
        },
        response: new Response(null, { status: 200 }),
      })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })

    const Host = defineComponent({
      setup() {
        return () =>
          h(CaseIncidentsDialog, {
            open: true,
            studentId: 'stu-1',
            linkedIncidents: [],
          })
      },
    })

    const wrapper = mount(Host, {
      attachTo: document.body,
      global: {
        plugins: [[VueQueryPlugin, { queryClient }]],
      },
    })
    await flushPromises()

    const dialogBodyText = document.body.textContent ?? ''
    expect(dialogBodyText).toContain('Daftar insiden santri belum bisa dimuat')
    expect(dialogBodyText).not.toContain(
      'Belum ada catatan pelanggaran atau kesiangan untuk santri ini.',
    )

    const saveBtn = Array.from(document.body.querySelectorAll('button')).find(
      (btn) => btn.textContent?.includes('Simpan Pilihan'),
    )
    expect(saveBtn?.disabled).toBe(true)

    const retryBtn = Array.from(document.body.querySelectorAll('button')).find(
      (btn) => btn.textContent?.includes('Coba lagi'),
    )
    expect(retryBtn).toBeDefined()
    retryBtn?.dispatchEvent(new MouseEvent('click', { bubbles: true }))
    await flushPromises()

    expect(getSpy).toHaveBeenCalledTimes(2)
    expect(document.body.textContent ?? '').toContain('Terlambat apel pagi')
    expect(saveBtn?.disabled).toBe(false)

    wrapper.unmount()
  })
})
