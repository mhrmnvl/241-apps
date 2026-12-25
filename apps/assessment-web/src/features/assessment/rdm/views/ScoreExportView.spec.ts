// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { createMemoryHistory, createRouter } from 'vue-router'
import ScoreExportView from './ScoreExportView.vue'
import { semesterApi } from '@/features/lookup/semester'
import * as teachingAssignmentLookup from '@/features/lookup/teaching-assignment'
import { parseAttachmentFilename } from '../utils/rdmDownload'

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => true }),
  useAuthSession: () => ({ hasPermission: () => true }),
}))

const panelStub = (name: string) =>
  defineComponent({
    name,
    props: {
      teachingAssignmentId: String,
      kind: String,
    },
    setup: (props) => () =>
      h(
        'div',
        { 'data-panel': name },
        `${props.teachingAssignmentId ?? ''} ${props.kind ?? ''}`.trim(),
      ),
  })

async function mountAt(exportKind: 'sumatif' | 'sas') {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/ekspor', component: ScoreExportView, meta: { exportKind } },
    ],
  })
  await router.push('/ekspor')
  await router.isReady()
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(ScoreExportView, {
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient }]],
      stubs: {
        RdmFillPanel: panelStub('RdmFillPanel'),
        RdmImportPanel: panelStub('RdmImportPanel'),
        RdmDownloadCard: panelStub('RdmDownloadCard'),
      },
    },
  })
  await flushPromises()
  return wrapper
}

describe('ScoreExportView & parseAttachmentFilename', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    vi.spyOn(semesterApi, 'listAll').mockResolvedValue([
      {
        id: 'sem-1',
        academicYearId: 'ay-1',
        typeId: 'st-1',
        startDate: '2026-07-01',
        endDate: '2026-12-31',
        isActive: true,
        academicYear: { id: 'ay-1', name: '2026/2027' },
        type: { id: 'st-1', code: 'ODD', name: 'Ganjil', sequence: 1 },
      },
    ])
  })

  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('auto-selects single assignment and shows import panel for sumatif and fill panel for sas', async () => {
    vi.spyOn(teachingAssignmentLookup, 'loadAssignments').mockResolvedValue({
      total: 1,
      rows: [
        {
          id: 'ta-7a',
          subjectId: 'sub-1',
          classroomId: 'cls-7a',
          semesterId: 'sem-1',
          employeeId: 'emp-1',
          passingScore: 75,
          subject: { id: 'sub-1', name: 'Matematika', code: 'MTK' },
          semester: {
            id: 'sem-1',
            academicYearId: 'ay-1',
            typeId: 'st-1',
            isActive: true,
            startDate: '2026-07-01',
            endDate: '2026-12-31',
            academicYear: { id: 'ay-1', name: '2026/2027', isActive: true },
          },
          classroom: {
            id: 'cls-7a',
            code: '7A',
            name: 'Kelas 7A',
            academicYearId: 'ay-1',
            capacity: 32,
            gradeId: 'grd-7',
            grade: { id: 'grd-7', name: 'VII', level: 7, isActive: true },
          },
        },
      ],
    })

    const sumatif = await mountAt('sumatif')
    expect(sumatif.find('[data-panel="RdmImportPanel"]').text()).toBe('ta-7a')

    const sas = await mountAt('sas')
    expect(sas.find('[data-panel="RdmFillPanel"]').text()).toBe('ta-7a sas')
  })

  it('parses RFC 5987 UTF-8 and quoted filenames from Content-Disposition headers', () => {
    expect(
      parseAttachmentFilename(
        "attachment; filename*=UTF-8''Nilai%20Sumatif%207A.xlsx",
        'fallback.xlsx',
      ),
    ).toBe('Nilai Sumatif 7A.xlsx')
    expect(
      parseAttachmentFilename(
        'attachment; filename="Nilai SAS 8B.xlsx"',
        'fallback.xlsx',
      ),
    ).toBe('Nilai SAS 8B.xlsx')
    expect(parseAttachmentFilename(null, 'Nilai SAS.xlsx')).toBe(
      'Nilai SAS.xlsx',
    )
  })
})
