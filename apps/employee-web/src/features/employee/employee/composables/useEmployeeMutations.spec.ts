// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { describe, expect, it, vi } from 'vitest'
import { employeeApi } from '../api/employeeApi'
import { useEmployeeMutations } from './useEmployeeMutations'

function useMounted() {
  let mutations!: ReturnType<typeof useEmployeeMutations>
  mount(
    {
      setup() {
        mutations = useEmployeeMutations()
        return () => null
      },
    },
    {
      global: {
        plugins: [[VueQueryPlugin, { queryClient: new QueryClient() }]],
      },
    },
  )
  return mutations
}

describe('useEmployeeMutations', () => {
  it('replaces the main position in one request, so a failure keeps the old one', async () => {
    const createPosition = vi
      .spyOn(employeeApi, 'createPosition')
      .mockRejectedValue(new Error('EMPLOYEE_POSITION_EXISTS'))

    await expect(
      useMounted().replacePrimaryPositionMutation.mutateAsync({
        employeeId: 'emp-1',
        positionId: 'pos-2',
        oldPositionLinkId: 'link-1',
      }),
    ).rejects.toThrow('EMPLOYEE_POSITION_EXISTS')

    expect(createPosition.mock.calls).toEqual([
      [
        'emp-1',
        {
          positionId: 'pos-2',
          hireDate: todayWib(),
          isPrimary: true,
          replacesId: 'link-1',
        },
      ],
    ])
  })
})
