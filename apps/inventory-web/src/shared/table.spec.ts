// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { defineComponent, ref } from 'vue'
import { describe, expect, it, vi } from 'vitest'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { usePersistentSelection } from './selection'
import { createExternalSelectColumn } from '@mts241alikhlash/ui'

interface TestRow {
  id: string
  label: string
}

describe('createExternalSelectColumn', () => {
  it('reflects unchecked, indeterminate, and checked header state and delegates toggles', () => {
    const visibleRows = ref<TestRow[]>([
      { id: '1', label: 'A' },
      { id: '2', label: 'B' },
    ])
    const selection = usePersistentSelection<TestRow>()
    const toggleAllSpy = vi.fn((checked: boolean) =>
      selection.toggleAll(visibleRows.value, checked),
    )

    const column = createExternalSelectColumn<TestRow>({
      rows: () => visibleRows.value,
      isSelected: selection.isSelected,
      toggleOne: selection.toggleOne,
      toggleAllVisible: toggleAllSpy,
      ariaLabelAll: 'Pilih semua aset',
      ariaLabelRow: 'Pilih aset',
    })

    expect(column.id).toBe('select')
    expect(column.enableSorting).toBe(false)
    expect(column.enableHiding).toBe(false)

    const renderHeader = column.header
    const renderCell = column.cell
    expect(typeof renderHeader).toBe('function')
    expect(typeof renderCell).toBe('function')

    if (
      typeof renderHeader !== 'function' ||
      typeof renderCell !== 'function'
    ) {
      return
    }

    const HeaderHost = defineComponent({
      setup() {
        return () => renderHeader({} as never)
      },
    })

    const headerWrapper = mount(HeaderHost)
    expect(headerWrapper.findComponent(Checkbox).props('modelValue')).toBe(
      false,
    )
    expect(
      headerWrapper.get('[role="checkbox"]').attributes('aria-label'),
    ).toBe('Pilih semua aset')

    selection.toggleOne(visibleRows.value[0], true)
    const partialWrapper = mount(HeaderHost)
    expect(partialWrapper.findComponent(Checkbox).props('modelValue')).toBe(
      'indeterminate',
    )

    partialWrapper.findComponent(Checkbox).vm.$emit('update:modelValue', true)
    expect(toggleAllSpy).toHaveBeenCalledWith(true)
    expect(selection.selectedCount.value).toBe(2)

    const allWrapper = mount(HeaderHost)
    expect(allWrapper.findComponent(Checkbox).props('modelValue')).toBe(true)

    const CellHost = defineComponent({
      setup() {
        return () =>
          renderCell({ row: { original: visibleRows.value[0] } } as never)
      },
    })
    const cellWrapper = mount(CellHost)
    expect(cellWrapper.findComponent(Checkbox).props('modelValue')).toBe(true)
    expect(cellWrapper.get('[role="checkbox"]').attributes('aria-label')).toBe(
      'Pilih aset',
    )

    cellWrapper.findComponent(Checkbox).vm.$emit('update:modelValue', false)
    expect(selection.isSelected('1')).toBe(false)
  })
})
