// @vitest-environment happy-dom
import { defineComponent, h, ref } from 'vue'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { useForm } from '@mts241alikhlash/ui/form'
import type { components } from '@mts241alikhlash/counseling-api'
import { counselingClient } from '@/shared/api/clients'
import StudentPickerField from '../components/StudentPickerField.vue'

type StudentReferenceDto = components['schemas']['StudentReferenceDto']
type StudentContextDto = components['schemas']['StudentContextDto']

const SAMPLE_STUDENTS: StudentReferenceDto[] = [
  {
    id: 'student-1',
    userId: 'user-s1',
    nis: '241001',
    nisn: '0091234567',
    status: 'ACTIVE',
    fullName: 'Ahmad Fauzan',
    gradeId: 'grade-7',
    gradeName: 'VII',
    classroomId: 'cls-7a',
    classroomName: 'VII-A',
  },
  {
    id: 'student-2',
    userId: 'user-s2',
    nis: '241002',
    nisn: null,
    status: 'ACTIVE',
    fullName: 'Budi Santoso',
    gradeId: 'grade-8',
    gradeName: 'VIII',
    classroomId: 'cls-8b',
    classroomName: 'VIII-B',
  },
]

const SAMPLE_CONTEXT: StudentContextDto = {
  studentId: 'student-99',
  studentUserId: 'user-s99',
  nis: '241099',
  fullName: 'Zaid Al-Ghazali',
  classroomId: 'cls-9a',
  classroomName: 'IX-A',
  fatherName: null,
  motherName: null,
  guardianName: null,
}

function mountPicker(initialModelValue = '', debounceMs = 200) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const modelValue = ref(initialModelValue)
  const onSelect = vi.fn()
  const onUpdate = vi.fn((next: string) => {
    modelValue.value = next
  })

  const Host = defineComponent({
    setup() {
      return () =>
        h(StudentPickerField, {
          name: 'studentId',
          label: 'Pilih Santri',
          modelValue: modelValue.value,
          debounceMs,
          'onUpdate:modelValue': onUpdate,
          onSelect,
        })
    },
  })

  const wrapper = mount(Host, {
    attachTo: document.body,
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
    },
  })

  return { wrapper, modelValue, onSelect, onUpdate }
}

function mountFormPicker(initialStudentId = '') {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  let formApi!: ReturnType<typeof useForm<{ studentId: string }>>

  const Host = defineComponent({
    setup() {
      formApi = useForm({
        initialValues: { studentId: initialStudentId },
      })
      return () =>
        h(StudentPickerField, {
          name: 'studentId',
          label: 'Pilih Santri',
          debounceMs: 200,
        })
    },
  })

  const wrapper = mount(Host, {
    attachTo: document.body,
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
    },
  })

  return { wrapper, formApi }
}

function getSearchInput(): HTMLInputElement {
  const input = document.body.querySelector<HTMLInputElement>(
    'input[aria-label="Cari nama atau NIS santri"]',
  )
  if (!input) {
    throw new Error('Search input inside combobox popover not found')
  }
  return input
}

function setNativeInput(input: HTMLInputElement, value: string) {
  input.value = value
  input.dispatchEvent(new Event('input', { bubbles: true }))
}

function findOptionByText(text: string): HTMLButtonElement {
  const options = Array.from(
    document.body.querySelectorAll<HTMLButtonElement>('[role="option"]'),
  )
  const match = options.find((el) => el.textContent?.includes(text))
  if (!match) {
    throw new Error(`Option containing "${text}" not found`)
  }
  return match
}

describe('StudentPickerField', () => {
  beforeEach(() => {
    vi.restoreAllMocks()
    vi.useFakeTimers()
  })

  afterEach(() => {
    vi.useRealTimers()
    document.body.innerHTML = ''
  })

  it('renders a single searchable combobox without a separate text input, debounces search inside popover, and emits selection', async () => {
    const getSpy = vi.spyOn(counselingClient, 'GET').mockImplementation(() =>
      Promise.resolve({
        data: {
          statusCode: 200,
          message: 'Success',
          data: SAMPLE_STUDENTS,
        },
        response: new Response(null, { status: 200 }),
      }),
    )

    const { wrapper, onSelect, onUpdate } = mountPicker('', 200)
    await flushPromises()

    expect(wrapper.find('input').exists()).toBe(false)
    expect(wrapper.text()).not.toContain('Cari Nama / NIS Santri')
    expect(getSpy).toHaveBeenCalledWith('/counseling-references/students', {
      params: { query: { search: undefined, limit: 20 } },
    })

    await wrapper.get('[role="combobox"]').trigger('click')
    await flushPromises()

    const searchInput = getSearchInput()
    setNativeInput(searchInput, 'Fauzan')
    await flushPromises()
    expect(getSpy).toHaveBeenCalledTimes(1)

    vi.advanceTimersByTime(210)
    await flushPromises()

    expect(getSpy).toHaveBeenCalledWith('/counseling-references/students', {
      params: { query: { search: 'Fauzan', limit: 20 } },
    })

    findOptionByText('Ahmad Fauzan · 241001 (VII-A)').click()
    await flushPromises()

    expect(onUpdate).toHaveBeenCalledWith('student-1')
    expect(onSelect).toHaveBeenCalledWith(SAMPLE_STUDENTS[0])
    expect(wrapper.get('[role="combobox"]').text()).toContain(
      'Ahmad Fauzan · 241001 (VII-A)',
    )

    wrapper.unmount()
  })

  it('resolves pre-selected studentId absent from search list via context endpoint and clears selectedCache on reset', async () => {
    const getSpy = vi
      .spyOn(counselingClient, 'GET')
      .mockImplementation((path, init) => {
        if (path === '/counseling-references/students/{studentId}/context') {
          return Promise.resolve({
            data: { statusCode: 200, message: 'Success', data: SAMPLE_CONTEXT },
            response: new Response(null, { status: 200 }),
          })
        }
        const params =
          init && typeof init === 'object'
            ? (Reflect.get(init, 'params') as
                { query?: { search?: string } } | undefined)
            : undefined
        const search = params?.query?.search
        const rows = search === 'Budi' ? [SAMPLE_STUDENTS[1]] : SAMPLE_STUDENTS
        return Promise.resolve({
          data: { statusCode: 200, message: 'Success', data: rows },
          response: new Response(null, { status: 200 }),
        })
      })

    const prefilled = mountPicker('student-99', 200)
    await flushPromises()

    expect(getSpy).toHaveBeenCalledWith(
      '/counseling-references/students/{studentId}/context',
      { params: { path: { studentId: 'student-99' } } },
    )
    expect(prefilled.wrapper.get('[role="combobox"]').text()).toContain(
      'Zaid Al-Ghazali · 241099 (IX-A)',
    )
    await prefilled.wrapper.get('[role="combobox"]').trigger('click')
    await flushPromises()
    expect(document.body.textContent ?? '').toContain(
      'Zaid Al-Ghazali · 241099 (IX-A)',
    )
    prefilled.wrapper.unmount()
    document.body.innerHTML = ''

    const resetCase = mountPicker('', 200)
    await flushPromises()

    await resetCase.wrapper.get('[role="combobox"]').trigger('click')
    await flushPromises()
    findOptionByText('Ahmad Fauzan · 241001 (VII-A)').click()
    await flushPromises()

    await resetCase.wrapper.get('[role="combobox"]').trigger('click')
    await flushPromises()
    setNativeInput(getSearchInput(), 'Budi')
    await flushPromises()
    vi.advanceTimersByTime(210)
    await flushPromises()

    expect(resetCase.wrapper.get('[role="combobox"]').text()).toContain(
      'Ahmad Fauzan · 241001',
    )

    resetCase.modelValue.value = ''
    await flushPromises()

    const portalText = document.body.textContent ?? ''
    expect(portalText).toContain('Budi Santoso · 241002')
    expect(portalText).not.toContain('Ahmad Fauzan · 241001')

    resetCase.wrapper.unmount()
  })

  it('resolves context and clears cache when bound via useForm without modelValue prop', async () => {
    const getSpy = vi
      .spyOn(counselingClient, 'GET')
      .mockImplementation((path) => {
        if (path === '/counseling-references/students/{studentId}/context') {
          return Promise.resolve({
            data: { statusCode: 200, message: 'Success', data: SAMPLE_CONTEXT },
            response: new Response(null, { status: 200 }),
          })
        }
        return Promise.resolve({
          data: { statusCode: 200, message: 'Success', data: SAMPLE_STUDENTS },
          response: new Response(null, { status: 200 }),
        })
      })

    const { wrapper, formApi } = mountFormPicker('student-99')
    await flushPromises()

    expect(getSpy).toHaveBeenCalledWith(
      '/counseling-references/students/{studentId}/context',
      { params: { path: { studentId: 'student-99' } } },
    )
    expect(wrapper.get('[role="combobox"]').text()).toContain(
      'Zaid Al-Ghazali · 241099 (IX-A)',
    )

    formApi.resetForm({ values: { studentId: '' } })
    await flushPromises()

    expect(wrapper.get('[role="combobox"]').text()).not.toContain(
      'Zaid Al-Ghazali',
    )

    wrapper.unmount()
  })

  it('shows an error message with retry action inside popover when student search fails', async () => {
    let shouldFail = true
    const getSpy = vi.spyOn(counselingClient, 'GET').mockImplementation(() => {
      if (shouldFail) {
        return Promise.resolve({
          error: {
            statusCode: 503,
            message: 'Layanan terkait mengembalikan respons gagal',
          },
          response: new Response(null, { status: 503 }),
        })
      }
      return Promise.resolve({
        data: {
          statusCode: 200,
          message: 'Success',
          data: SAMPLE_STUDENTS,
        },
        response: new Response(null, { status: 200 }),
      })
    })

    const { wrapper } = mountPicker('', 200)
    await flushPromises()

    await wrapper.get('[role="combobox"]').trigger('click')
    await flushPromises()

    expect(document.body.textContent ?? '').toContain(
      'Gagal memuat daftar santri',
    )
    const retryBtn = document.body.querySelector<HTMLButtonElement>(
      '[data-testid="student-picker-retry"]',
    )
    expect(retryBtn).not.toBeNull()

    shouldFail = false
    retryBtn?.click()
    await flushPromises()

    expect(getSpy).toHaveBeenCalledTimes(2)
    expect(document.body.textContent ?? '').toContain(
      'Ahmad Fauzan · 241001 (VII-A)',
    )

    wrapper.unmount()
  })
})
