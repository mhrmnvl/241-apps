// @vitest-environment happy-dom
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import examErrors from '@mts241alikhlash/web-shared/errors/exam.json'
import { addErrorSentences } from '@mts241alikhlash/web-shared/utils/error-sentences'
import ImportPreviewPanel from './ImportPreviewPanel.vue'
import type { ImportPreview } from '@/features/exam-bank/types'

addErrorSentences(examErrors)

const refusal = (code: string, data: Record<string, unknown> = {}) => ({
  code,
  message: code,
  data,
})

const preview = (overrides: Partial<ImportPreview> = {}): ImportPreview => ({
  authorName: 'Siti Aminah',
  canSave: true,
  counts: {
    MULTIPLE_CHOICE: 3,
    MULTIPLE_RESPONSE: 1,
    TRUE_FALSE: 0,
    SHORT_ANSWER: 2,
    ESSAY: 1,
  },
  points: {
    MULTIPLE_CHOICE: 3,
    MULTIPLE_RESPONSE: 2,
    TRUE_FALSE: 0,
    SHORT_ANSWER: 4,
    ESSAY: 10,
  },
  duplicateRows: [],
  errors: [],
  identity: {
    version: 2,
    teacherName: 'Siti Aminah',
    nik: '3201010101010001',
    subjectName: 'Matematika',
    gradeLevel: 7,
  },
  total: 7,
  totalPoints: 42,
  warnings: [],
  ...overrides,
})

const mountPanel = (
  overrides: Partial<ImportPreview> = {},
  confirmDuplicates = false,
) =>
  mount(ImportPreviewPanel, {
    props: { preview: preview(overrides), confirmDuplicates },
  })

describe('ImportPreviewPanel', () => {
  it('shows the identity read from the file', () => {
    const text = mountPanel().text()

    expect(text).toContain('Guru')
    expect(text).toContain('Siti Aminah')
    expect(text).toContain('NIK')
    expect(text).toContain('3201010101010001')
    expect(text).toContain('Mata Pelajaran')
    expect(text).toContain('Matematika')
    expect(text).toContain('Tingkat')
    expect(text).toContain('7')
  })

  it('counts each question type with its label and shows the totals', () => {
    const rows = mountPanel().findAll('[role="status"] > div')

    expect(rows.map((row) => row.get('dt').text())).toEqual([
      'Pilihan ganda',
      'Pilihan ganda kompleks',
      'Benar atau salah',
      'Isian singkat',
      'Uraian',
      'Total',
    ])
    expect(
      rows.map((row) => row.findAll('dd span').map((span) => span.text())),
    ).toEqual([
      ['3', '3'],
      ['1', '2'],
      ['0', '0'],
      ['2', '4'],
      ['1', '10'],
      ['7', '42'],
    ])
  })

  it('lists every error with its row, and without a row when it is 0', () => {
    const wrapper = mountPanel({
      canSave: false,
      errors: [
        { row: 0, refusal: refusal('UNKNOWN_QUESTION_TYPE') },
        {
          row: 4,
          refusal: refusal('KEY_NOT_AMONG_CHOICES', { choiceKey: 'E' }),
        },
      ],
    })

    expect(wrapper.text()).toContain('Jenis soal tidak dikenal.')
    expect(wrapper.text()).not.toContain('Baris 0')
    expect(wrapper.text()).toContain(
      'Baris 4: Kunci E tidak ada di antara pilihan soal ini.',
    )
  })

  it('lists every warning', () => {
    const wrapper = mountPanel({ warnings: [refusal('EXTRA_TABLE_IGNORED')] })

    expect(wrapper.text()).toContain('Tabel tambahan diabaikan.')
  })

  it('shows no duplicate notice or checkbox without duplicates', () => {
    const wrapper = mountPanel()

    expect(wrapper.text()).not.toContain('Soal ganda')
    expect(wrapper.find('[role="checkbox"]').exists()).toBe(false)
  })

  it('asks for the duplicate confirmation and reports the tick', async () => {
    const wrapper = mountPanel({ canSave: false, duplicateRows: [3, 5] })

    expect(wrapper.text()).toContain('Baris 3, 5 berisi soal yang sama.')
    expect(wrapper.text()).toContain('Simpan walau ada soal ganda')
    await wrapper.get('[role="checkbox"]').trigger('click')

    expect(wrapper.emitted('update:confirmDuplicates')).toEqual([[true]])
  })

  it('shows the checkbox as ticked when confirmDuplicates is set', () => {
    const wrapper = mountPanel({ canSave: false, duplicateRows: [3] }, true)

    expect(wrapper.get('[role="checkbox"]').attributes('aria-checked')).toBe(
      'true',
    )
  })
})
