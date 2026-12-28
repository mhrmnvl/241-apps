// @vitest-environment happy-dom
import { describe, expect, it, vi } from 'vitest'
import { h } from 'vue'
import { mount } from '@vue/test-utils'
import type { DataTableColumnDef } from './dataTableFeatures'
import ActiveBadge from './ActiveBadge.vue'
import DataTable from './DataTable.vue'
import { Badge } from './ui/badge'
import { TooltipProvider } from './ui/tooltip'

interface Row {
  id: string
  name: string
}

const columns: DataTableColumnDef[] = [
  { id: 'select', header: 'Pilih', cell: () => 'x', size: 40 },
  { accessorKey: 'name', header: 'Nama' },
  { id: 'status', header: 'Status', cell: () => 's', size: 120 },
  { id: 'actions', header: 'Aksi', cell: () => 'a', size: 60 },
]
const data: Row[] = [{ id: '1', name: 'Ahmad' }]

const headers = (w: ReturnType<typeof mount>) => (label: string) =>
  w.findAll('th').find((th) => th.text() === label)!

describe('DataTable pinned columns', () => {
  it('pins only actions to the right by default', () => {
    const th = headers(mount(DataTable, { props: { columns, data } }))
    expect(th('Aksi').classes()).toEqual(
      expect.arrayContaining(['sticky', 'border-l']),
    )
    expect((th('Aksi').element as HTMLElement).style.right).toBe('0px')
    expect((th('Aksi').element as HTMLElement).style.width).toBe('')
    expect(th('Status').classes()).not.toContain('sticky')
    expect(th('Pilih').classes()).not.toContain('sticky')
  })

  it('pins left and several right columns without overlap', () => {
    const w = mount(DataTable, {
      props: {
        columns,
        data,
        pinnedColumns: { left: ['select'], right: ['status', 'actions'] },
      },
    })
    const th = headers(w)
    const style = (key: string) => (th(key).element as HTMLElement).style
    expect(style('Pilih').left).toBe('0px')
    expect(style('Aksi').right).toBe('0px')
    expect(style('Status').right).toBe('60px')
    expect(style('Status').width).toBe('120px')
    expect(th('Pilih').classes()).toContain('border-r')
    expect(th('Status').classes()).toContain('border-l')
    expect(th('Aksi').classes()).not.toContain('border-l')
    expect(th('Nama').classes()).not.toContain('sticky')
  })

  it('applies the same pins to body cells', () => {
    const w = mount(DataTable, {
      props: {
        columns,
        data,
        pinnedColumns: { left: ['select'], right: ['status', 'actions'] },
      },
    })
    const cells = w.findAll('td')
    expect((cells[0].element as HTMLElement).style.left).toBe('0px')
    expect((cells[2].element as HTMLElement).style.right).toBe('60px')
    expect((cells[3].element as HTMLElement).style.right).toBe('0px')
    expect(cells[1].classes()).not.toContain('sticky')
  })
})

describe('DataTable mobile cards', () => {
  const cardColumns: DataTableColumnDef[] = [
    { id: 'no', header: 'No', cell: () => '1' },
    { accessorKey: 'name', header: 'Nama', meta: { strong: true } },
    { id: 'wave', header: 'Gelombang', cell: () => 'G1' },
    {
      id: 'status',
      header: 'Status',
      cell: () => 'Diterima',
      meta: { mobileValue: () => 'Diterima' },
    },
    {
      id: 'secret',
      header: 'Rahasia',
      cell: () => 'x',
      meta: { mobile: 'hide' },
    },
    { id: 'actions', header: 'Aksi', cell: () => 'menu' },
  ]
  const rows: Row[] = [
    { id: '1', name: 'Ahmad' },
    { id: '2', name: 'Budi' },
  ]
  const mountCards = (extra: Record<string, unknown> = {}) =>
    mount(DataTable, {
      props: { columns: cardColumns, data: rows, mobile: 'cards', ...extra },
    })

  it('keeps the table for desktop and hides it on phones', () => {
    const w = mountCards()
    const wrapper = w.get('table').element.parentElement!.parentElement!
    expect(wrapper.className).toContain('hidden')
    expect(wrapper.className).toContain('md:block')
    expect(w.find('[data-slot="data-table-cards"]').exists()).toBe(true)
  })

  it('draws no cards unless the cards mode is on', () => {
    const w = mount(DataTable, { props: { columns: cardColumns, data: rows } })
    expect(w.find('[data-slot="data-table-cards"]').exists()).toBe(false)
  })

  it('shows the strong column as the title and the others as label and value', () => {
    const cards = mountCards().get('[data-slot="data-table-cards"]')
    const first = cards.findAll('li')[0]
    expect(first.text()).toContain('Ahmad')
    expect(first.text()).toContain('Gelombang')
    expect(first.text()).toContain('G1')
    expect(first.text()).toContain('Diterima')
    expect(first.text()).toContain('menu')
  })

  it('leaves out the number and the hidden columns but keeps the status label', () => {
    const first = mountCards().get('[data-slot="data-table-cards"] li')
    expect(first.text()).not.toContain('No:')
    expect(first.text()).not.toContain('Rahasia')
    expect(first.text()).toContain('Status')
  })

  it('never makes a card a link', () => {
    expect(
      mountCards()
        .find('[data-slot="data-table-cards"] [role="link"]')
        .exists(),
    ).toBe(false)
  })

  it('shows the empty text and a compact pager', () => {
    const empty = mountCards({ data: [] })
    expect(empty.get('[data-slot="data-table-cards"]').text()).toContain(
      'Tidak ada data.',
    )
    const paged = mountCards({ totalItems: 40, pageSize: 10 })
    const text = paged.get('[data-slot="data-table-cards"]').text()
    expect(text).toContain('1 / 4')
    expect(text).toContain('dari 40')
  })

  it('draws the select cell at the left of the card', () => {
    const selectable: DataTableColumnDef[] = [
      {
        id: 'select',
        header: 'Pilih',
        cell: () => h('input', { type: 'checkbox', 'data-test': 'pick' }),
      },
      ...cardColumns,
    ]
    const w = mount(DataTable, {
      props: { columns: selectable, data: rows, mobile: 'cards' },
    })
    const first = w.get('[data-slot="data-table-cards"] li')
    expect(first.find('[data-test="pick"]').exists()).toBe(true)
    expect(first.text()).not.toContain('Pilih:')
    expect(
      first.element.firstElementChild!.querySelector('[data-test="pick"]'),
    ).not.toBeNull()
  })

  it('uses the mobile label and the mobile value of a column', () => {
    const columns: DataTableColumnDef[] = [
      { accessorKey: 'name', header: 'Nama', meta: { strong: true } },
      {
        id: 'note',
        header: 'Catatan',
        cell: () => h('b', 'rich'),
        meta: { mobileLabel: 'Info', mobileValue: () => 'plain' },
      },
    ]
    const w = mount(DataTable, {
      props: { columns, data: rows, mobile: 'cards' },
    })
    const text = w.get('[data-slot="data-table-cards"] li').text()
    expect(text).toContain('Info')
    expect(text).toContain('plain')
    expect(text).not.toContain('rich')
  })

  it('shows a status as a badge on phones too, not as plain text', () => {
    const columns: DataTableColumnDef[] = [
      { accessorKey: 'name', header: 'Nama', meta: { strong: true } },
      {
        id: 'status',
        header: 'Status',
        cell: () => h(Badge, { variant: 'success' }, () => 'Lunas'),
        meta: { mobileValue: () => 'Lunas' },
      },
      {
        id: 'active',
        header: 'Keaktifan',
        cell: () => h(ActiveBadge, { isActive: true }),
        meta: { mobileValue: () => 'Aktif' },
      },
      {
        id: 'noted',
        header: 'Pembatalan',
        cell: () => h(TooltipProvider, null, () => h(Badge, () => 'Batal')),
        meta: { mobileValue: () => 'Batal' },
      },
    ]
    const w = mount(DataTable, {
      props: { columns, data: rows, mobile: 'cards' },
    })
    const card = w.get('[data-slot="data-table-cards"] li')
    const badges = card.findAll('[data-slot="badge"]').map((b) => b.text())
    expect(badges).toEqual(['Lunas', 'Aktif', 'Batal'])
  })

  it('puts the phone filter beside the toolbar and the header actions below', () => {
    const w = mount(DataTable, {
      props: {
        columns: cardColumns,
        data: rows,
        mobile: 'cards',
        totalItems: 40,
        pageSize: 10,
      },
      slots: {
        actions: 'Tambah',
        'mobile-filter': 'Filter',
        search: 'Cari',
      },
    })
    const bar = w.findAll('div').find((d) => d.classes().includes('md:hidden'))!
    expect(bar.text()).toContain('Filter')
    expect(bar.text()).toContain('Cari')
    expect(bar.text()).toContain('Tambah')
  })

  const phoneToolbar = (w: ReturnType<typeof mount>) =>
    w.findAll('.flex-col.md\\:hidden')

  it('keeps the built-in search on phones', async () => {
    const w = mountCards({ filterColumn: 'name', filterPlaceholder: 'Cari' })
    await phoneToolbar(w)[0].get('input[type="search"]').setValue('Budi')
    const cards = w.get('[data-slot="data-table-cards"]')
    expect(cards.text()).toContain('Budi')
    expect(cards.text()).not.toContain('Ahmad')
  })

  it('shows the desktop filters and search on phones by default', () => {
    const w = mount(DataTable, {
      props: { columns: cardColumns, data: rows, mobile: 'cards' },
      slots: { filters: 'Tahun', search: 'Kirim' },
    })
    expect(phoneToolbar(w)[0].text()).toContain('Tahun')
    expect(phoneToolbar(w)[0].text()).toContain('Kirim')
  })

  it('leaves the phone filters to a page that gives its own button', () => {
    const w = mount(DataTable, {
      props: { columns: cardColumns, data: rows, mobile: 'cards' },
      slots: { filters: 'Tahun', 'mobile-filter': 'Filter', search: 'Cari' },
    })
    expect(phoneToolbar(w)[0].text()).toBe('FilterCari')
  })

  it('draws no phone toolbar when there is nothing to put in it', () => {
    expect(phoneToolbar(mountCards())).toHaveLength(0)
  })
})

describe('DataTable hidden pagination', () => {
  const many: Row[] = Array.from({ length: 25 }, (_, i) => ({
    id: String(i),
    name: `Siswa ${i + 1}`,
  }))

  it('shows every row when pagination is hidden', () => {
    const w = mount(DataTable, {
      props: { columns, data: many, hidePagination: true },
    })
    expect(w.findAll('tbody tr')).toHaveLength(25)
  })

  it('still pages rows when pagination is shown', () => {
    const w = mount(DataTable, {
      props: { columns, data: many, pageSize: 10 },
    })
    expect(w.findAll('tbody tr')).toHaveLength(10)
  })
})

describe('DataTable row click', () => {
  const interactiveColumns: DataTableColumnDef[] = [
    { id: 'select', header: 'Pilih', cell: () => 'x', size: 40 },
    {
      accessorKey: 'name',
      header: 'Nama',
      cell: ({ row }) =>
        h('div', [
          h('span', (row.original as Row).name),
          h('button', { type: 'button', class: 'inline-btn' }, 'Salin'),
        ]),
    },
    { id: 'actions', header: 'Aksi', cell: () => 'a', size: 60 },
  ]

  it('emits rowClick on row click with cursor-pointer and ignores actions, select, and buttons', async () => {
    const onRowClick = vi.fn()
    const w = mount(DataTable, {
      props: { columns: interactiveColumns, data, onRowClick },
    })

    const tr = w.get('tbody tr')
    expect(tr.classes()).toContain('cursor-pointer')

    const cells = w.findAll('tbody td')
    await cells[0].trigger('click')
    await cells[2].trigger('click')
    await w.get('.inline-btn').trigger('click')
    expect(onRowClick).not.toHaveBeenCalled()

    await cells[1].trigger('click')
    expect(onRowClick).toHaveBeenCalledTimes(1)
    expect(onRowClick).toHaveBeenCalledWith(data[0])
  })

  it('emits rowClick on mobile cards and ignores actions/select wrappers', async () => {
    const onRowClick = vi.fn()
    const w = mount(DataTable, {
      props: {
        columns: interactiveColumns,
        data,
        mobile: 'cards',
        onRowClick,
      },
    })

    const card = w.get('[data-slot="data-table-cards"] li')
    expect(card.classes()).toContain('cursor-pointer')

    await card.findAll('div')[0].trigger('click')
    await w.get('.inline-btn').trigger('click')
    expect(onRowClick).not.toHaveBeenCalled()

    await card.get('span').trigger('click')
    expect(onRowClick).toHaveBeenCalledTimes(1)
    expect(onRowClick).toHaveBeenCalledWith(data[0])
  })

  it('respects rowClickable predicate and omits cursor-pointer when no handler is bound', async () => {
    const plain = mount(DataTable, { props: { columns, data } })
    expect(plain.get('tbody tr').classes()).not.toContain('cursor-pointer')

    const onRowClick = vi.fn()
    const rows: Row[] = [
      { id: '1', name: 'Ahmad' },
      { id: '2', name: 'Budi' },
    ]
    const w = mount(DataTable, {
      props: {
        columns,
        data: rows,
        rowClickable: (row: object) => (row as Row).id === '2',
        onRowClick,
      },
    })
    const trs = w.findAll('tbody tr')
    expect(trs[0].classes()).not.toContain('cursor-pointer')
    expect(trs[1].classes()).toContain('cursor-pointer')

    await trs[0].trigger('click')
    expect(onRowClick).not.toHaveBeenCalled()

    await trs[1].trigger('click')
    expect(onRowClick).toHaveBeenCalledWith(rows[1])
  })
})

describe('DataTable footer and expanded rows', () => {
  const twoRows: Row[] = [
    { id: '1', name: 'Ahmad' },
    { id: '2', name: 'Budi' },
  ]
  const nameColumns: DataTableColumnDef[] = [
    { accessorKey: 'name', header: 'Nama' },
    { id: 'score', header: 'Nilai', cell: () => '80' },
  ]

  it('renders a footer slot only when one is given', () => {
    const without = mount(DataTable, {
      props: { columns: nameColumns, data: twoRows, hidePagination: true },
    })
    expect(without.find('tfoot').exists()).toBe(false)

    const withFooter = mount(DataTable, {
      props: { columns: nameColumns, data: twoRows, hidePagination: true },
      slots: { footer: () => h('tr', [h('td', 'Total')]) },
    })
    expect(withFooter.find('tfoot').text()).toContain('Total')
  })

  it('shows the expanded slot under the rows it opens, spanning every column', () => {
    const w = mount(DataTable, {
      props: {
        columns: nameColumns,
        data: twoRows,
        hidePagination: true,
        rowExpanded: (row: object) => (row as Row).id === '2',
      },
      slots: {
        expanded: ({ row }: { row: object }) =>
          h('p', `rincian ${(row as Row).name}`),
      },
    })
    const bodyRows = w.findAll('tbody tr')
    const texts = bodyRows.map((tr) => tr.text())

    expect(texts).toContain('rincian Budi')
    expect(texts).not.toContain('rincian Ahmad')
    expect(texts.indexOf('rincian Budi')).toBe(
      texts.findIndex((t) => t.includes('Budi') && !t.includes('rincian')) + 1,
    )
    const expandedCell = bodyRows
      .find((tr) => tr.text() === 'rincian Budi')!
      .find('td')
    expect(expandedCell.attributes('colspan')).toBe('2')
  })
})

describe('DataTable sorting', () => {
  const rows = [
    { id: '1', name: 'Budi', total: 5 },
    { id: '2', name: 'Ahmad', total: 9 },
    { id: '3', name: 'Citra', total: 1 },
  ]
  const sortColumns: DataTableColumnDef[] = [
    { accessorKey: 'name', header: 'Nama' },
    { accessorKey: 'total', header: 'Jumlah' },
    { id: 'actions', header: 'Aksi', cell: () => 'a', enableSorting: false },
  ]
  const names = (w: ReturnType<typeof mount>) =>
    w.findAll('tbody tr').map((tr) => tr.find('td').text())

  it('sorts rows by a clicked header, then reverses, then restores the order', async () => {
    const w = mount(DataTable, {
      props: { columns: sortColumns, data: rows, pageSize: 10 },
    })

    await w.get('th button').trigger('click')
    expect(names(w)).toEqual(['Ahmad', 'Budi', 'Citra'])
    expect(w.findAll('th')[0].attributes('aria-sort')).toBe('ascending')

    await w.get('th button').trigger('click')
    expect(names(w)).toEqual(['Citra', 'Budi', 'Ahmad'])
    expect(w.findAll('th')[0].attributes('aria-sort')).toBe('descending')

    await w.get('th button').trigger('click')
    expect(names(w)).toEqual(['Budi', 'Ahmad', 'Citra'])
  })

  it('gives no button to columns that opt out of sorting', () => {
    const w = mount(DataTable, {
      props: { columns: sortColumns, data: rows, pageSize: 10 },
    })

    expect(w.findAll('th button')).toHaveLength(2)
  })

  it('does not sort a page of a server-paged table by itself', () => {
    const w = mount(DataTable, {
      props: { columns: sortColumns, data: rows, totalItems: 30, pageSize: 10 },
    })

    expect(w.findAll('th button')).toHaveLength(0)
  })

  it('hands the sort to the parent when it controls it', async () => {
    const controlled: DataTableColumnDef[] = [
      {
        id: 'total',
        header: 'Jumlah',
        cell: () => 'x',
        meta: { sortable: true },
      },
      { id: 'plain', header: 'Biasa', cell: () => 'y' },
    ]
    const w = mount(DataTable, {
      props: {
        columns: controlled,
        data: rows,
        totalItems: 3,
        sort: null,
      },
    })

    expect(w.findAll('th button')).toHaveLength(1)
    await w.get('th button').trigger('click')
    expect(w.emitted('update:sort')![0]).toEqual([{ id: 'total', desc: false }])

    await w.setProps({ sort: { id: 'total', desc: false } })
    expect(w.findAll('th')[0].attributes('aria-sort')).toBe('ascending')
    await w.get('th button').trigger('click')
    expect(w.emitted('update:sort')![1]).toEqual([{ id: 'total', desc: true }])

    await w.setProps({ sort: { id: 'total', desc: true } })
    await w.get('th button').trigger('click')
    expect(w.emitted('update:sort')![2]).toEqual([null])
  })
})
