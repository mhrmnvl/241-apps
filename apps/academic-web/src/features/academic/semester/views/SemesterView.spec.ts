// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, nextTick } from 'vue'
import { useAuthStore } from '@mts241alikhlash/platform/auth'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { academicYearApi } from '@/features/academic/academic-year'
import { semesterTypeApi } from '@/features/academic/semester-type'
import { semesterApi } from '../api/semesterApi'
import type { RolloverSummary, Semester } from '../types'
import SemesterView from './SemesterView.vue'
import RolloverSemesterDialog from '../components/RolloverSemesterDialog.vue'
import SemesterConfirmDialogs from '../components/SemesterConfirmDialogs.vue'

const STUBS = {
  DataTable: {
    props: ['data', 'columns'],
    template: '<div data-testid="semester-table" />',
  },
  DataTableEmpty: true,
  SemesterFormDialog: true,
  RolloverSemesterDialog: {
    props: ['open', 'rolloverSummary', 'isRollingOver', 'semesters'],
    template:
      '<div data-testid="rollover-dialog" :data-open="String(open)" :data-has-summary="String(Boolean(rolloverSummary))" />',
  },
  SemesterConfirmDialogs: {
    props: [
      'confirmAction',
      'rolloverSuggestion',
      'isProcessing',
      'isRollingOver',
    ],
    emits: [
      'acceptConfirm',
      'acceptSuggestion',
      'cancelConfirm',
      'dismissSuggestion',
    ],
    template: `
      <div>
        <button
          v-if="confirmAction"
          data-testid="confirm-activate"
          @click="$emit('acceptConfirm')"
        />
        <div
          v-if="rolloverSuggestion"
          data-testid="rollover-suggestion"
          :data-rolling="String(isRollingOver)"
        >
          <button
            data-testid="accept-suggestion"
            :disabled="isRollingOver"
            @click="$emit('acceptSuggestion')"
          >
            {{ isRollingOver ? 'Menyalin...' : 'Ya, Salin' }}
          </button>
        </div>
      </div>
    `,
  },
}

const ODD: Semester = {
  id: 'sem-odd',
  academicYearId: 'ay-2026',
  academicYear: { id: 'ay-2026', name: '2026/2027' },
  typeId: 'type-odd',
  type: { id: 'type-odd', code: 'ODD', name: 'Ganjil', sequence: 1 },
  isActive: true,
  _count: { enrollments: 120, teachingAssignments: 10 },
}

const EVEN: Semester = {
  id: 'sem-even',
  academicYearId: 'ay-2026',
  academicYear: { id: 'ay-2026', name: '2026/2027' },
  typeId: 'type-even',
  type: { id: 'type-even', code: 'EVEN', name: 'Genap', sequence: 2 },
  isActive: false,
  _count: { enrollments: 0, teachingAssignments: 0 },
}

const SUMMARY: RolloverSummary = {
  classrooms: { created: 6, skipped: 0 },
  enrollments: { created: 120, skipped: 0 },
  supervisors: { created: 6, skipped: 0 },
  teachingAssignments: { created: 10, skipped: 0 },
  schedules: { created: 40, skipped: 0 },
}

function mountSemesterView(permissions: string[]) {
  const authStore = useAuthStore()
  authStore.setUser({
    id: 'user-1',
    username: 'staff',
    isActive: true,
    name: 'Staf',
    roles: [],
    permissions,
  })

  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  })

  const Host = defineComponent({
    components: { TooltipProvider, SemesterView },
    template: '<TooltipProvider><SemesterView /></TooltipProvider>',
  })

  return mount(Host, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs: STUBS,
    },
  })
}

async function activateEven(wrapper: ReturnType<typeof mountSemesterView>) {
  const table = wrapper.findComponent(STUBS.DataTable)
  const columns = table.props('columns') as {
    id?: string
    cell?: (ctx: { row: { original: Semester } }) => {
      props?: { onManage?: () => void }
    }
  }[]
  const actionsCol = columns.find((col) => col.id === 'actions')
  actionsCol?.cell?.({ row: { original: EVEN } }).props?.onManage?.()
  await nextTick()

  await wrapper.find('[data-testid="confirm-activate"]').trigger('click')
}

describe('SemesterView rollover suggestion guardrails', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.restoreAllMocks()
    vi.spyOn(semesterApi, 'list').mockResolvedValue([ODD, EVEN])
    vi.spyOn(academicYearApi, 'list').mockResolvedValue([])
    vi.spyOn(semesterTypeApi, 'list').mockResolvedValue([])
    vi.spyOn(semesterApi, 'activate').mockResolvedValue({
      ...EVEN,
      isActive: true,
    })
  })

  it('explains passing scores and manual rosters before either copy action', () => {
    const manual = mount(RolloverSemesterDialog, {
      props: {
        open: true,
        semesters: [ODD, EVEN],
        isRollingOver: false,
        rolloverSummary: null,
      },
      attachTo: document.body,
      global: { stubs: { DialogPortal: { template: '<div><slot /></div>' } } },
    })
    const suggested = mount(SemesterConfirmDialogs, {
      props: {
        confirmAction: null,
        rolloverSuggestion: { source: ODD, target: EVEN },
        isProcessing: false,
        isRollingOver: false,
      },
      global: {
        stubs: {
          ConfirmDialog: {
            props: ['description'],
            template: '<div>{{ description }}</div>',
          },
        },
      },
    })
    for (const dialog of [manual, suggested]) {
      expect(dialog.text()).toContain('KKM')
      expect(dialog.text()).toMatch(/pengurus kelas/i)
      expect(dialog.text()).toMatch(/anggota ekstrakurikuler/i)
      dialog.unmount()
    }
  })

  it('does not show rollover suggestion after activation when user lacks semesters.create', async () => {
    const wrapper = mountSemesterView(['semesters.read', 'semesters.update'])
    await flushPromises()

    await activateEven(wrapper)
    await flushPromises()

    expect(wrapper.find('[data-testid="rollover-suggestion"]').exists()).toBe(
      false,
    )
  })

  it('keeps suggestion dialog open with loading state during rollover and clears stale summary before opening RolloverSemesterDialog', async () => {
    let finish!: (summary: RolloverSummary) => void
    const pending = new Promise<RolloverSummary>((resolve) => {
      finish = resolve
    })
    vi.spyOn(semesterApi, 'rollover').mockReturnValue(pending)
    const wrapper = mountSemesterView([
      'semesters.read',
      'semesters.update',
      'semesters.create',
    ])
    await flushPromises()

    await activateEven(wrapper)
    await flushPromises()

    expect(wrapper.get('[data-testid="rollover-suggestion"]').isVisible()).toBe(
      true,
    )

    await wrapper.find('[data-testid="accept-suggestion"]').trigger('click')
    await nextTick()

    const suggestionDuringLoad = wrapper.get(
      '[data-testid="rollover-suggestion"]',
    )
    expect(suggestionDuringLoad.attributes('data-rolling')).toBe('true')
    expect(suggestionDuringLoad.text()).toContain('Menyalin...')

    finish(SUMMARY)
    await flushPromises()

    expect(wrapper.find('[data-testid="rollover-suggestion"]').exists()).toBe(
      false,
    )

    const rolloverButton = wrapper
      .findAll('button')
      .find((btn) => btn.text().includes('Salin Data'))
    await rolloverButton?.trigger('click')
    await nextTick()

    const dialog = wrapper.find('[data-testid="rollover-dialog"]')
    expect(dialog.attributes('data-open')).toBe('true')
    expect(dialog.attributes('data-has-summary')).toBe('false')
  })
})
