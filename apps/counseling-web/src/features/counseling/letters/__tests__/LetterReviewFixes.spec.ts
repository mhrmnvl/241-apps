// @vitest-environment happy-dom
import { defineComponent, h } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import {
  DRAFT_LETTER,
  WARM_INCIDENT,
  CACHED_INCIDENT,
  signInCounselor,
} from './letterReviewFixtures'
import { counselingClient } from '@/shared/api/clients'
import LinkIncidentEvidenceDialog from '../components/LinkIncidentEvidenceDialog.vue'
import { createInitialLetterValues } from '../schemas/letterFormDefaults'
import { toUpdateLetterInput } from '../schemas/letterFormMappers'
import LetterDetailView from '../views/LetterDetailView.vue'
import LetterFormView from '../views/LetterFormView.vue'

describe('Task 14 review regression checks', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('pre-fills LetterFormView immediately from warm-cached incident & student context, supports activityId without parent recipient overwrite, and alerts on secondary query error', async () => {
    signInCounselor([
      'counseling-letters.read',
      'counseling-letters.create',
      'counseling-dashboard.read',
      'counseling-incidents.read',
      'counseling-activities.read',
    ])

    let failSigners = true
    vi.spyOn(counselingClient, 'GET').mockImplementation((path) => {
      if (path === '/counseling-signers') {
        if (failSigners) return Promise.reject(new Error('Signers error'))
        return Promise.resolve({
          data: { statusCode: 200, message: 'Success', data: [] },
          response: new Response(null, { status: 200 }),
        })
      }
      if (path === '/counseling-incidents/{id}') {
        return Promise.resolve({
          data: { statusCode: 200, message: 'Success', data: WARM_INCIDENT },
          response: new Response(null, { status: 200 }),
        })
      }
      if (path === '/counseling-references/students/{studentId}/context') {
        return Promise.resolve({
          data: {
            statusCode: 200,
            message: 'Success',
            data: {
              studentId: 'stu-warm-1',
              studentUserId: 'usr-sw1',
              nis: '241001',
              fullName: 'Ahmad Fauzi',
              classroomId: 'cls-8a',
              classroomName: 'VIII-A',
              fatherName: 'Bapak Mahmud',
              motherName: null,
              guardianName: null,
            },
          },
          response: new Response(null, { status: 200 }),
        })
      }
      if (path === '/counseling-activities/{id}') {
        return Promise.resolve({
          data: {
            statusCode: 200,
            message: 'Success',
            data: {
              id: 'act-warm-1',
              title: 'Olimpiade Sains',
              startDate: '2026-12-15',
              endDate: '2026-12-16',
            },
          },
          response: new Response(null, { status: 200 }),
        })
      }
      return Promise.resolve({
        data: { statusCode: 200, message: 'Success', data: [] },
        response: new Response(null, { status: 200 }),
      })
    })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })
    queryClient.setQueryData(
      ['counseling', 'incident', 'inc-warm-1'],
      WARM_INCIDENT,
    )
    queryClient.setQueryData(
      ['counseling', 'references', 'student-context', 'stu-warm-1'],
      {
        studentId: 'stu-warm-1',
        studentUserId: 'usr-sw1',
        nis: '241001',
        fullName: 'Ahmad Fauzi',
        classroomId: 'cls-8a',
        classroomName: 'VIII-A',
        fatherName: 'Bapak Mahmud',
        motherName: null,
        guardianName: null,
      },
    )
    queryClient.setQueryData(['counseling', 'activity', 'act-warm-1'], {
      id: 'act-warm-1',
      title: 'Olimpiade Sains',
      startDate: '2026-12-15',
      endDate: '2026-12-16',
    })

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/letters', component: { template: '<div />' } },
        { path: '/letters/create', component: LetterFormView },
      ],
    })
    await router.push(
      '/letters/create?incidentId=inc-warm-1&studentId=stu-warm-1&letterType=WARNING_LETTER',
    )
    await router.isReady()

    const wrapper = mount(
      defineComponent({
        setup() {
          return () => h(TooltipProvider, null, () => h(LetterFormView))
        },
      }),
      {
        attachTo: document.body,
        global: {
          plugins: [router, [VueQueryPlugin, { queryClient }]],
        },
      },
    )
    await flushPromises()

    expect(
      (wrapper.find('input[name="parentName"]').element as HTMLInputElement)
        .value,
    ).toBe('Bapak Mahmud')
    expect(
      (wrapper.find('input[name="ethicsArticle"]').element as HTMLInputElement)
        .value,
    ).toBe('Pasal 12 Ayat 1')
    expect(
      (
        wrapper.find('textarea[name="ethicsDescription"]')
          .element as HTMLTextAreaElement
      ).value,
    ).toBe('Keluar asrama malam hari tanpa izin')
    expect(wrapper.find('[data-testid="secondary-query-alert"]').exists()).toBe(
      true,
    )

    failSigners = false
    await wrapper
      .find('[data-testid="secondary-query-alert"] button')
      .trigger('click')
    await flushPromises()
    expect(wrapper.find('[data-testid="secondary-query-alert"]').exists()).toBe(
      false,
    )

    wrapper.unmount()
    document.body.innerHTML = ''

    const routerAct = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/letters', component: { template: '<div />' } },
        { path: '/letters/create', component: LetterFormView },
      ],
    })
    await routerAct.push(
      '/letters/create?activityId=act-warm-1&studentId=stu-warm-1',
    )
    await routerAct.isReady()

    const wrapperAct = mount(
      defineComponent({
        setup() {
          return () => h(TooltipProvider, null, () => h(LetterFormView))
        },
      }),
      {
        attachTo: document.body,
        global: {
          plugins: [routerAct, [VueQueryPlugin, { queryClient }]],
        },
      },
    )
    await flushPromises()

    expect(
      (
        wrapperAct.find('input[name="activityName"]')
          .element as HTMLInputElement
      ).value,
    ).toBe('Olimpiade Sains')
    expect(
      (
        wrapperAct.find('input[name="recipientName"]')
          .element as HTMLInputElement
      ).value,
    ).toBe('')
    wrapperAct.unmount()
  })

  it('LinkIncidentEvidenceDialog hides false empty message on query error and keeps auto-selected incident on reopen', async () => {
    signInCounselor(['counseling-letters.update', 'counseling-incidents.read'])

    const getSpy = vi
      .spyOn(counselingClient, 'GET')
      .mockImplementation((path) => {
        if (path === '/counseling-incidents') {
          return Promise.resolve({
            data: {
              statusCode: 200,
              message: 'Success',
              data: [CACHED_INCIDENT],
              meta: { total: 1, page: 1, limit: 100 },
            },
            response: new Response(null, { status: 200 }),
          })
        }
        return Promise.reject(new Error('Detail error'))
      })

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })

    const openRef = { value: false }
    const wrapper = mount(
      defineComponent({
        setup() {
          return () =>
            h(TooltipProvider, null, () =>
              h(LinkIncidentEvidenceDialog, {
                open: openRef.value,
                letter: DRAFT_LETTER,
              }),
            )
        },
      }),
      {
        attachTo: document.body,
        global: {
          plugins: [[VueQueryPlugin, { queryClient }]],
        },
      },
    )

    openRef.value = true
    await wrapper.setProps({})
    await flushPromises()
    wrapper.unmount()
    document.body.innerHTML = ''

    const wrapperReopen = mount(
      defineComponent({
        setup() {
          return () =>
            h(TooltipProvider, null, () =>
              h(LinkIncidentEvidenceDialog, {
                open: true,
                letter: DRAFT_LETTER,
              }),
            )
        },
      }),
      {
        attachTo: document.body,
        global: {
          plugins: [[VueQueryPlugin, { queryClient }]],
        },
      },
    )
    await flushPromises()

    expect(
      getSpy.mock.calls.some(
        (call) => call[0] === '/counseling-incidents/{id}',
      ),
    ).toBe(true)
    expect(document.body.textContent).toContain(
      'Data bukti insiden belum bisa dimuat',
    )
    expect(document.body.textContent).not.toContain(
      'Insiden terpilih belum memiliki berkas bukti.',
    )
    wrapperReopen.unmount()
    document.body.innerHTML = ''

    const wrapperEmpty = mount(
      defineComponent({
        setup() {
          return () =>
            h(TooltipProvider, null, () =>
              h(LinkIncidentEvidenceDialog, {
                open: true,
                letter: { ...DRAFT_LETTER, studentId: 'stu-no-incidents' },
              }),
            )
        },
      }),
      {
        attachTo: document.body,
        global: {
          plugins: [[VueQueryPlugin, { queryClient }]],
        },
      },
    )
    await flushPromises()
    expect(document.body.textContent).toContain(
      'Santri belum memiliki catatan insiden untuk ditautkan.',
    )
    wrapperEmpty.unmount()
  })

  it('toUpdateLetterInput omits blank city on PATCH', () => {
    const base = createInitialLetterValues('2026-12-08', {
      studentId: 'stu-1',
    })
    const blankPayload = toUpdateLetterInput({ ...base, city: '   ' })
    expect('city' in blankPayload).toBe(false)

    const filledPayload = toUpdateLetterInput({ ...base, city: 'Garut' })
    expect(filledPayload.city).toBe('Garut')
  })

  it('handles delete and issue rejections on LetterDetailView without unhandled rejection or navigation', async () => {
    signInCounselor([
      'counseling-letters.read',
      'counseling-letters.delete',
      'counseling-letters.issue',
    ])

    vi.spyOn(counselingClient, 'GET').mockResolvedValue({
      data: { statusCode: 200, message: 'Success', data: DRAFT_LETTER },
      response: new Response(null, { status: 200 }),
    })
    vi.spyOn(counselingClient, 'DELETE').mockRejectedValue(
      new Error('Delete failed'),
    )
    vi.spyOn(counselingClient, 'POST').mockRejectedValue(
      new Error('Issue failed'),
    )

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/letters', component: { template: '<div />' } },
        { path: '/letters/:id', component: LetterDetailView },
      ],
    })
    await router.push('/letters/ltr-1')
    await router.isReady()

    const queryClient = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    })

    const wrapper = mount(
      defineComponent({
        setup() {
          return () => h(TooltipProvider, null, () => h(LetterDetailView))
        },
      }),
      {
        attachTo: document.body,
        global: {
          plugins: [router, [VueQueryPlugin, { queryClient }]],
        },
      },
    )
    await flushPromises()

    await wrapper.find('[data-testid="delete-letter-button"]').trigger('click')
    await flushPromises()

    const confirmDeleteBtn = Array.from(
      document.body.querySelectorAll('button'),
    ).find((b) => b.textContent?.includes('Hapus Draf'))
    confirmDeleteBtn?.click()
    await flushPromises()

    expect(router.currentRoute.value.fullPath).toBe('/letters/ltr-1')

    await wrapper.find('[data-testid="issue-letter-button"]').trigger('click')
    await flushPromises()

    const confirmIssueBtn = Array.from(
      document.body.querySelectorAll('button'),
    ).find((b) => b.textContent?.includes('Ya, Terbitkan'))
    confirmIssueBtn?.click()
    await flushPromises()

    expect(router.currentRoute.value.fullPath).toBe('/letters/ltr-1')
    wrapper.unmount()
  })
})
