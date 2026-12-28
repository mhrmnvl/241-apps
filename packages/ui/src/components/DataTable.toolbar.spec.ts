// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { RowData } from '@tanstack/vue-table'
import { choiceKey } from './data-table/columnChoice'
import type { DataTableProps } from './data-table/types'
import type { DataTableColumnDef } from './dataTableFeatures'
import DataTable from './DataTable.vue'

const WIDE = 'Gelombang,Kelas,Status,Ayah,Ibu,Alamat,Kota,Telepon'.split(',')

const wideColumns: DataTableColumnDef[] = [
  { id: 'no', header: 'No', cell: () => '1' },
  { accessorKey: 'name', header: 'Nama', meta: { strong: true } },
  ...WIDE.map((header) => ({
    id: header,
    header,
    cell: () => `isi ${header}`,
  })),
  { id: 'actions', header: 'Aksi', cell: () => 'a' },
]
const data = [{ id: '1', name: 'Ahmad' }]

const mounted: ReturnType<typeof mount>[] = []

function mountTable(
  options: {
    props?: Partial<DataTableProps<RowData>>
    slots?: Record<string, string>
  } = {},
) {
  const wrapper = mount(DataTable, {
    attachTo: document.body,
    props: { columns: wideColumns, data, ...options.props },
    slots: options.slots,
  })
  mounted.push(wrapper)
  return wrapper
}

type Table = ReturnType<typeof mountTable>

const heads = (table: Table) => table.findAll('th').map((th) => th.text())
const buttonsNamed = (table: Table, text: string) =>
  table.findAll('button').filter((button) => button.text().startsWith(text))
const inPage = (selector: string, text: string) =>
  [...document.body.querySelectorAll<HTMLElement>(selector)].find((node) =>
    node.textContent?.includes(text),
  )
const wideBar = (table: Table) => table.get('[data-slot="table-toolbar"]')
const phoneBar = (table: Table) =>
  table.get('[data-slot="table-toolbar-phone"]')

async function openColumns(table: Table) {
  await buttonsNamed(table, 'Kolom')[0].trigger('keydown', { key: 'Enter' })
  await flushPromises()
}

async function choose(selector: string, text: string) {
  inPage(selector, text)!.click()
  await flushPromises()
}

beforeEach(() => localStorage.clear())

afterEach(() => {
  while (mounted.length) mounted.pop()?.unmount()
  document.body.innerHTML = ''
})

describe('choosing columns', () => {
  it('hides a column, remembers it and brings it back', async () => {
    const table = mountTable()
    await openColumns(table)
    await choose('[role="menuitemcheckbox"]', 'Alamat')

    expect(heads(table)).not.toContain('Alamat')
    expect(table.text()).not.toContain('isi Alamat')
    expect(inPage('[role="menu"]', '10 dari 11 tampil')).toBeDefined()
    expect(buttonsNamed(table, 'Kolom')[0].text()).toContain('10/11')
    expect(heads(mountTable())).not.toContain('Alamat')

    await choose('[role="menuitem"]', 'Atur Ulang')
    expect(heads(table)).toContain('Alamat')
    expect(localStorage).toHaveLength(0)
  })

  it('never offers the main column, the number and the actions', async () => {
    await openColumns(mountTable())
    const offered = [
      ...document.body.querySelectorAll('[role="menuitemcheckbox"]'),
    ].map((item) => item.textContent?.trim())
    expect(offered).toEqual(WIDE)
  })

  it('is left out of a small table and of a table with a total row', () => {
    const small = mountTable({ props: { columns: wideColumns.slice(0, 9) } })
    expect(buttonsNamed(small, 'Kolom')).toHaveLength(0)
    const totals = mountTable({ slots: { footer: '<tr><td>Total</td></tr>' } })
    expect(buttonsNamed(totals, 'Kolom')).toHaveLength(0)
  })

  it('keeps every detail on the phone cards', async () => {
    const table = mountTable({ props: { mobile: 'cards' } })
    await openColumns(table)
    await choose('[role="menuitemcheckbox"]', 'Alamat')
    expect(table.get('[data-slot="data-table-cards"]').text()).toContain(
      'isi Alamat',
    )
    expect(table.find('[data-slot="table-toolbar-phone"]').exists()).toBe(false)
  })

  it('ignores a saved choice it cannot read', () => {
    localStorage.setItem(choiceKey(wideColumns), '{oops')
    const quiet = vi.spyOn(console, 'error').mockImplementation(() => undefined)
    expect(heads(mountTable())).toContain('Alamat')
    quiet.mockRestore()
  })
})

describe('the bar', () => {
  const slots = {
    search: '<input type="search">',
    filters: '<select id="kelas"></select>',
    actions: '<button>Tambah</button>',
  }

  it('puts columns, search and filters in one bar, actions beside it', () => {
    const bar = wideBar(mountTable({ slots })).get('[data-slot="table-bar"]')
    expect(bar.html()).toMatch(/Kolom[\s\S]*type="search"[\s\S]*id="kelas"/)
    expect(bar.text()).not.toContain('Tambah')
  })

  it('joins fields in the bar and leaves a checkbox or switch whole', () => {
    const bar = wideBar(mountTable({ slots })).get('[data-slot="table-bar"]')
    const joined = [
      ...bar
        .classes()
        .join(' ')
        .matchAll(/_:is\((\S+)\)\]:rounded-[lr]-none/g),
    ]
    expect(joined).toHaveLength(2)
    for (const [, controls] of joined) {
      expect(controls).toContain('[role=checkbox]')
      expect(controls).toContain('[role=switch]')
    }
  })

  it('shows the same search and filters on phones', () => {
    const table = mountTable({ slots, props: { mobile: 'cards' } })
    expect(phoneBar(table).find('input[type="search"]').exists()).toBe(true)
    expect(phoneBar(table).find('#kelas').exists()).toBe(true)
  })

  it('draws no bar when there is nothing to put in it', () => {
    const table = mountTable({ props: { columns: wideColumns.slice(0, 4) } })
    expect(table.find('[data-slot="table-toolbar"]').exists()).toBe(false)
  })
})

describe('folded filters', () => {
  const clearStatus = vi.fn()
  const clearClass = vi.fn()
  const activeFilters = [
    { label: 'Status', text: 'Aktif', clear: clearStatus },
    { label: 'Kelas', text: 'VII-A', clear: clearClass },
  ]
  const slots = { filters: '<input id="status">' }

  it('keeps the fields behind one button with the number in use', async () => {
    const table = mountTable({ slots, props: { activeFilters } })
    expect(table.find('#status').exists()).toBe(false)
    const [button] = buttonsNamed(table, 'Filter')
    expect(button.text()).toContain('2')

    await button.trigger('click')
    await flushPromises()
    expect(document.querySelector('[role="dialog"] #status')).not.toBeNull()

    await choose('[role="dialog"] button', 'Atur Ulang')
    expect(clearStatus).toHaveBeenCalledOnce()
    expect(clearClass).toHaveBeenCalledOnce()
  })

  it('names every filter in use and clears one alone', async () => {
    clearClass.mockClear()
    clearStatus.mockClear()
    const table = mountTable({
      slots,
      props: { activeFilters, mobile: 'cards' },
    })
    for (const bar of [wideBar(table), phoneBar(table)]) {
      expect(bar.text()).toContain('Status: Aktif')
      expect(bar.text()).toContain('Kelas: VII-A')
    }
    await wideBar(table)
      .get('[aria-label="Hapus filter Kelas: VII-A"]')
      .trigger('click')
    expect(clearClass).toHaveBeenCalledOnce()
    expect(clearStatus).not.toHaveBeenCalled()
  })

  it('shows only the button when no filter is in use', () => {
    const table = mountTable({ slots, props: { activeFilters: [] } })
    expect(buttonsNamed(table, 'Filter')[0].text()).toBe('Filter')
    expect(table.findAll('[aria-label^="Hapus filter"]')).toHaveLength(0)
  })
})
