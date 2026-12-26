// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { expect, it, vi } from 'vitest'
import { AcademicPeriodFilter } from '@/features/lookup/semester'
import RoomDrilldownEventFilters from './RoomDrilldownEventFilters.vue'
import RoomDrilldownEventTable from './RoomDrilldownEventTable.vue'

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: () => false }),
}))

const FILTERS = { semesterId: 'semester-1', eventStatusFilter: 'ALL' as const }

it.each([
  [
    'table',
    () =>
      mount(RoomDrilldownEventTable, {
        props: {
          ...FILTERS,
          events: [],
          loading: false,
          page: 1,
          pageSize: 10,
          search: '',
        },
      }),
  ],
  [
    'filter dialog',
    () =>
      mount(RoomDrilldownEventFilters, { props: { ...FILTERS, open: true } }),
  ],
])('passes the chosen semester on from the %s', async (_, open) => {
  const wrapper = open()
  await flushPromises()
  const filter = wrapper.findComponent(AcademicPeriodFilter)
  expect(filter.props('semesterId')).toBe('semester-1')
  filter.vm.$emit('update:semesterId', 'semester-2')
  expect(wrapper.emitted('update:semesterId')).toEqual([['semester-2']])
})
