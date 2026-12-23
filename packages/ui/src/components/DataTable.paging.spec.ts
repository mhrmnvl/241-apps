// @vitest-environment happy-dom
import { describe, expect, it } from 'vitest'
import { mount } from '@vue/test-utils'
import type { DataTableColumnDef } from './dataTableFeatures'
import DataTable from './DataTable.vue'

const columns: DataTableColumnDef[] = [{ accessorKey: 'name', header: 'Nama' }]
const rowsOf = (count: number) =>
  Array.from({ length: count }, (_, index) => ({
    id: String(index),
    name: `Baris ${index + 1}`,
  }))

function table(count: number, props: Record<string, unknown> = {}) {
  return mount(DataTable, { props: { columns, data: rowsOf(count), ...props } })
}

const bar = (wrapper: ReturnType<typeof table>) =>
  wrapper.text().includes('baris per halaman')
const bodyRows = (wrapper: ReturnType<typeof table>) =>
  wrapper.findAll('tbody tr').length

describe('DataTable paging rule', () => {
  it.each([
    [0, false],
    [50, false],
    [51, true],
  ])('with %i rows at the default size shows the bar: %s', (count, shown) => {
    expect(bar(table(count))).toBe(shown)
  })

  it('starts with 50 rows', () => {
    expect(bodyRows(table(60))).toBe(50)
  })

  it('keeps the bar for 30 rows shown 10 at a time', async () => {
    const wrapper = table(30, { pageSize: 10 })
    expect(bar(wrapper)).toBe(true)
    await wrapper.setProps({ page: 3 })
    expect(wrapper.text()).toContain('Baris 30')
  })

  it('keeps the rows-per-page choice for 80 rows at 100 per page', () => {
    expect(bar(table(80, { pageSize: 100 }))).toBe(true)
  })

  it('counts the filtered rows', async () => {
    const wrapper = mount(DataTable, {
      props: {
        columns,
        data: rowsOf(60).map((row, index) => ({
          ...row,
          name: index < 5 ? `Cocok ${index}` : row.name,
        })),
        filterColumn: 'name',
      },
    })
    expect(bar(wrapper)).toBe(true)
    await wrapper.get('input').setValue('Cocok')
    await new Promise((resolve) => setTimeout(resolve, 400))
    expect(bodyRows(wrapper)).toBe(5)
    expect(bar(wrapper)).toBe(false)
  })

  it('draws every row when the pager is hidden on purpose', () => {
    const wrapper = table(120, { hidePagination: true })
    expect(bodyRows(wrapper)).toBe(120)
    expect(bar(wrapper)).toBe(false)
  })

  it('hides the phone pager and the phone rows choice by the same rule', () => {
    const phone = (count: number) =>
      table(count, { mobile: 'cards' }).findAll('[role="combobox"]').length
    expect(phone(50)).toBe(0)
    expect(phone(51)).toBeGreaterThan(0)
  })

  it('returns to page 1 when the last row of page 2 is deleted', async () => {
    const wrapper = table(50, { totalItems: 51, page: 2 })
    await wrapper.setProps({ data: [], totalItems: 50 })
    expect(wrapper.emitted('update:page')).toEqual([[1]])
  })

  it('stays on the page while the next one loads', async () => {
    const wrapper = table(50, { totalItems: 120, page: 2 })
    await wrapper.setProps({ data: [], totalItems: 0, isLoading: true })
    expect(wrapper.emitted('update:page')).toBeUndefined()
  })
})
