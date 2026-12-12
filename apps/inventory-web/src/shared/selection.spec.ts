import { describe, expect, it } from 'vitest'
import { usePersistentSelection } from './selection'

interface SampleRow {
  id: string
  name: string
}

const page1: SampleRow[] = [
  { id: 'row-1', name: 'Laptop A' },
  { id: 'row-2', name: 'Proyektor B' },
]

const page2: SampleRow[] = [
  { id: 'row-3', name: 'Printer C' },
  { id: 'row-4', name: 'Meja D' },
]

describe('usePersistentSelection', () => {
  it('retains page-1 selections when toggling page-2 rows', () => {
    const selection = usePersistentSelection<SampleRow>()

    selection.toggleOne(page1[0], true)
    selection.toggleOne(page2[1], true)

    expect(selection.selectedCount.value).toBe(2)
    expect(selection.isSelected('row-1')).toBe(true)
    expect(selection.isSelected('row-4')).toBe(true)
    expect(selection.isSelected('row-2')).toBe(false)
    expect(selection.selectedItems.value.map((item) => item.id)).toEqual([
      'row-1',
      'row-4',
    ])
    expect(selection.selectedMap.value.size).toBe(2)
  })

  it('unchecks a single row without affecting other selections', () => {
    const selection = usePersistentSelection<SampleRow>()

    selection.toggleOne(page1[0], true)
    selection.toggleOne(page1[1], true)
    selection.toggleOne(page1[0], false)

    expect(selection.selectedCount.value).toBe(1)
    expect(selection.isSelected('row-1')).toBe(false)
    expect(selection.isSelected('row-2')).toBe(true)
  })

  it('toggles only visible rows in toggleAll while preserving off-page selections', () => {
    const selection = usePersistentSelection<SampleRow>()

    selection.toggleOne(page1[0], true)
    selection.toggleAll(page2, true)

    expect(selection.selectedItems.value.map((item) => item.id)).toEqual([
      'row-1',
      'row-3',
      'row-4',
    ])

    selection.toggleAll(page2, false)

    expect(selection.selectedItems.value.map((item) => item.id)).toEqual([
      'row-1',
    ])
    expect(selection.isSelected('row-1')).toBe(true)
    expect(selection.isSelected('row-3')).toBe(false)
    expect(selection.isSelected('row-4')).toBe(false)
  })

  it('clears all selected rows', () => {
    const selection = usePersistentSelection<SampleRow>()

    selection.toggleAll(page1, true)
    selection.toggleAll(page2, true)
    expect(selection.selectedCount.value).toBe(4)

    selection.clear()

    expect(selection.selectedCount.value).toBe(0)
    expect(selection.selectedItems.value).toEqual([])
    expect(selection.selectedMap.value.size).toBe(0)
  })
})
