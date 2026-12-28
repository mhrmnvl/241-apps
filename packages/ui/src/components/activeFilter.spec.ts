import { describe, expect, it } from 'vitest'
import { ref } from 'vue'
import { activeDateRange, activeFilter } from './activeFilter'

describe('activeFilter', () => {
  it('names the choice and clears it back to the empty value', () => {
    const status = ref<'ALL' | 'PAID'>('PAID')
    const [filter] = activeFilter('Status', status, { PAID: 'Lunas' })
    expect(filter).toMatchObject({ label: 'Status', text: 'Lunas' })
    filter.clear()
    expect(status.value).toBe('ALL')
    expect(activeFilter('Status', status, { PAID: 'Lunas' })).toEqual([])
  })

  it('reads the name from a list of options', () => {
    const classroom = ref('c1')
    const options = [
      { value: '', label: 'Semua kelas' },
      { value: 'c1', label: 'VII-A' },
    ]
    const [filter] = activeFilter('Kelas', classroom, options, '')
    expect(filter.text).toBe('VII-A')
    filter.clear()
    expect(classroom.value).toBe('')
  })

  it('reads the name from records and from a function', () => {
    const fund = ref('f1')
    const [named] = activeFilter('Pos Dana', fund, [{ id: 'f1', name: 'SPP' }])
    expect(named.text).toBe('SPP')
    const day = ref('2026-12-28')
    const [dated] = activeFilter('Tanggal', day, (value) => `H ${value}`, '')
    expect(dated.text).toBe('H 2026-12-28')
  })

  it('stays quiet about a name that is not loaded yet', () => {
    expect(activeFilter('Kelas', ref('c9'), [])[0].text).toBe('')
  })
})

describe('activeDateRange', () => {
  it('shows one or both days and clears them together', () => {
    const range = ref({ start: '2026-12-01', end: '2026-12-28' })
    const [filter] = activeDateRange('Tanggal', range)
    expect(filter.text).toBe('1 Des 2026 – 28 Des 2026')
    filter.clear()
    expect(range.value).toEqual({ start: '', end: '' })
    expect(activeDateRange('Tanggal', range)).toEqual([])
    range.value = { start: '2026-12-01', end: '' }
    expect(activeDateRange('Tanggal', range)[0].text).toBe('1 Des 2026')
  })
})
