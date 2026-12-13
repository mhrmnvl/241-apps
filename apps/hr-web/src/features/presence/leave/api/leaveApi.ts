import { presenceClient, unwrap } from '@/shared/api/clients'
import type {
  CreateLeaveRequestInput,
  LeaveBalance,
  LeaveRequest,
} from '../types'

export const leaveApi = {
  listMine(): Promise<LeaveRequest[]> {
    return unwrap(presenceClient.GET('/presence/leave-requests/me'))
  },

  listMyBalances(): Promise<LeaveBalance[]> {
    return unwrap(presenceClient.GET('/presence/leave-balances/me'))
  },

  listRequests(): Promise<LeaveRequest[]> {
    return unwrap(presenceClient.GET('/presence/leave-requests'))
  },

  submit(body: CreateLeaveRequestInput): Promise<LeaveRequest> {
    return unwrap(presenceClient.POST('/presence/leave-requests', { body }))
  },

  withdraw(id: string): Promise<LeaveRequest> {
    return unwrap(
      presenceClient.POST('/presence/leave-requests/{id}/withdraw', {
        params: { path: { id } },
      }),
    )
  },

  approve(id: string): Promise<LeaveRequest> {
    return unwrap(
      presenceClient.POST('/presence/leave-requests/{id}/approve', {
        params: { path: { id } },
      }),
    )
  },

  reject(id: string, reason: string): Promise<LeaveRequest> {
    return unwrap(
      presenceClient.POST('/presence/leave-requests/{id}/reject', {
        params: { path: { id } },
        body: { reason },
      }),
    )
  },
}
