// @vitest-environment happy-dom
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import { nextTick } from 'vue'
import { Select } from '@mts241alikhlash/ui/select'
import AcademicPeriodSelects from './AcademicPeriodSelects.vue'

const semester = (
  id: string,
  year: number,
  type: string,
  isActive = false,
) => ({
  id,
  academicYearId: `ay-${year}`,
  startDate: type === 'ODD' ? `${year}-07-01` : `${year + 1}-01-01`,
  isActive,
  academicYear: { name: `${year}/${year + 1}` },
  type: { name: type },
})

const semesters = [
  semester('26-even', 2026, 'EVEN', true),
  semester('26-odd', 2026, 'ODD'),
  semester('25-even', 2025, 'EVEN'),
  semester('25-odd', 2025, 'ODD'),
]
const noneActive = semesters.map((item) => ({ ...item, isActive: false }))

const last = (wrapper: ReturnType<typeof mountSelects>) =>
  wrapper.emitted('update:semesterId')?.at(-1)?.[0]

function mountSelects(props: {
  semesters: typeof semesters
  semesterId?: string
  failed?: boolean
}) {
  return mount(AcademicPeriodSelects, { props })
}

describe('AcademicPeriodSelects', () => {
  it('starts with the active semester', () => {
    expect(last(mountSelects({ semesters }))).toBe('26-even')
  })

  it('keeps the semester that was already chosen', () => {
    const wrapper = mountSelects({ semesters, semesterId: '25-odd' })
    expect(wrapper.emitted('update:semesterId')).toBeUndefined()
    expect(
      wrapper.findAllComponents(Select).map((item) => item.props('modelValue')),
    ).toEqual(['ay-2025', '25-odd'])
  })

  it('chooses no old semester when none is active and says so', () => {
    const wrapper = mountSelects({ semesters: noneActive })
    expect(wrapper.emitted('update:semesterId')).toBeUndefined()
    expect(wrapper.text()).toContain('Belum ada semester aktif')
  })

  it('stays silent while the semesters are not loaded', () => {
    expect(mountSelects({ semesters: [] }).text()).not.toContain(
      'Belum ada semester aktif',
    )
  })

  it('takes the active semester of a chosen year, otherwise its first', async () => {
    const wrapper = mountSelects({ semesters, semesterId: '26-even' })
    const years = wrapper.findAllComponents(Select)[0]
    years.vm.$emit('update:modelValue', 'ay-2025')
    await nextTick()
    expect(last(wrapper)).toBe('25-odd')
    years.vm.$emit('update:modelValue', 'ay-2026')
    await nextTick()
    expect(last(wrapper)).toBe('26-even')
  })

  it('says that the semesters failed to load and offers another try', async () => {
    const wrapper = mountSelects({ semesters: [], failed: true })
    expect(wrapper.get('[role="alert"]').text()).toContain(
      'Daftar semester belum bisa dimuat',
    )
    await wrapper.get('[role="alert"] button').trigger('click')
    expect(wrapper.emitted('retry')).toHaveLength(1)
  })
})
