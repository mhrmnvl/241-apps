// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import { h } from 'vue'
import {
  Table,
  TableBody,
  TableFooter,
  TableHead,
  TableHeader,
  TableRow,
} from '.'

const table = () =>
  mount(Table, {
    slots: {
      default: () => [
        h(TableHeader, null, () =>
          h(TableRow, null, () => h(TableHead, null, () => 'Nama')),
        ),
        h(TableFooter, null, () => h(TableRow, null, () => 'Total')),
      ],
    },
  })

describe('table', () => {
  it('the head keeps its colour while the mouse is on it', () => {
    const head = table().get('thead').classes()
    expect(head).toContain('bg-table-header')
    expect(head).toContain('[&_tr:hover]:bg-table-header')
    expect(table().get('th').classes()).toContain(
      'text-table-header-foreground',
    )
  })

  it('every table has striped rows, a colour on the row itself wins', () => {
    const body = mount(TableBody).classes()
    expect(body).toContain('[:where(&>tr:nth-child(even))]:bg-table-stripe')
  })

  it('a total row has its own light tint', () => {
    const foot = table().get('tfoot').classes()
    expect(foot).toContain('bg-table-footer')
    expect(foot).not.toContain('bg-table-header')
  })
})
