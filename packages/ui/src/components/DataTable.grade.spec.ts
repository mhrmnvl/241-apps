// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { expect, it } from 'vitest'
import DataTable from './DataTable.vue'

it('sorts a grade column by class level', async () => {
  const wrapper = mount(DataTable, {
    props: {
      columns: [
        {
          accessorKey: 'classroom',
          header: 'Kelas',
          meta: { sortKind: 'grade' },
        },
      ],
      data: ['IX-A', 'VIII-A', 'VII-B', 'VII-A'].map((classroom) => ({
        classroom,
      })),
      pageSize: 10,
    },
  })
  await wrapper.get('th button').trigger('click')
  expect(wrapper.findAll('tbody td').map((cell) => cell.text())).toEqual([
    'VII-A',
    'VII-B',
    'VIII-A',
    'IX-A',
  ])
})
