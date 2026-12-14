// @vitest-environment happy-dom
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent } from 'vue'
import { createPinia, setActivePinia } from 'pinia'
import { useExamBankStore } from '@/features/exam-bank/stores/examBankStore'
import { usePackageCreate } from './usePackageCreate'

const { create } = vi.hoisted(() => ({ create: vi.fn() }))
vi.mock('../services/examPackageService', () => ({
  examPackageService: { create },
}))

const pair = (subjectId: string, gradeId: string) => ({
  subjectId,
  subjectName: subjectId === 'math' ? 'Matematika' : 'IPA',
  gradeId,
  gradeLevel: gradeId === 'g7' ? 7 : 8,
  gradeName: null,
})

function seed(pairs: ReturnType<typeof pair>[], all = false) {
  const store = useExamBankStore()
  store.scope = { all, employeeId: 'e1', pairs }
}

function setup() {
  let form!: ReturnType<typeof usePackageCreate>
  mount(
    defineComponent({
      setup() {
        form = usePackageCreate()
        return () => null
      },
    }),
  )
  return form
}

describe('usePackageCreate', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.clearAllMocks()
  })

  it('names what is missing only after the first attempt', async () => {
    seed([pair('math', 'g7'), pair('math', 'g8'), pair('ipa', 'g8')])
    const form = setup()

    expect(form.errors.value.title).toBeUndefined()

    await form.submit()
    expect(form.errors.value.title).toBe('Judul wajib diisi.')
    expect(form.errors.value.subjectId).toBe('Mata pelajaran wajib dipilih.')
    expect(form.errors.value.gradeId).toBe('Tingkat wajib dipilih.')
    expect(create).not.toHaveBeenCalled()
  })

  it('refuses a title longer than the server allows', async () => {
    seed([pair('math', 'g7')])
    const form = setup()
    form.setFieldValue('title', 'a'.repeat(201))

    expect(await form.submit()).toBeUndefined()
    expect(form.errors.value.title).toBe('Judul maksimal 200 karakter.')
  })

  it('preselects the only subject and grade a teacher has', () => {
    seed([pair('math', 'g7')])
    const form = setup()

    expect(form.values.subjectId).toBe('math')
    expect(form.values.gradeId).toBe('g7')
  })

  it('limits the grades to the chosen subject and clears one that no longer fits', async () => {
    seed([pair('math', 'g7'), pair('math', 'g8'), pair('ipa', 'g8')])
    const form = setup()

    form.setFieldValue('subjectId', 'math')
    await flushPromises()
    expect(form.gradeOptions.value.map((option) => option.id)).toEqual([
      'g7',
      'g8',
    ])
    form.setFieldValue('gradeId', 'g7')
    form.setFieldValue('subjectId', 'ipa')
    await flushPromises()

    expect(form.gradeOptions.value.map((option) => option.id)).toEqual(['g8'])
    expect(form.values.gradeId).toBe('g8')
  })

  it('creates the package and returns its id', async () => {
    seed([pair('math', 'g7')])
    create.mockResolvedValue({ success: true, data: { id: 'p9' } })
    const form = setup()
    form.setFieldValue('title', '  ASAS Matematika ')

    expect(await form.submit()).toBe('p9')
    expect(create).toHaveBeenCalledWith({
      title: 'ASAS Matematika',
      subjectId: 'math',
      gradeId: 'g7',
    })
  })

  it('keeps the server message and returns nothing when it is refused', async () => {
    seed([pair('math', 'g7')])
    create.mockResolvedValue({
      success: false,
      error: 'Mapel bukan ampuan Anda',
    })
    const form = setup()
    form.setFieldValue('title', 'ASAS')

    expect(await form.submit()).toBeNull()
    expect(form.error.value).toBe('Mapel bukan ampuan Anda')
    expect(form.saving.value).toBe(false)
  })
})
