import { presenceClient, unwrap } from '@/shared/api/clients'
import type {
  CreateLeaveTypeInput,
  LeaveType,
  UpdateLeaveTypeInput,
} from '../types'

export const leaveTypeApi = {
  list(includeInactive = true): Promise<LeaveType[]> {
    return unwrap(
      presenceClient.GET('/presence/leave-types', {
        params: { query: { includeInactive } },
      }),
    )
  },

  create(body: CreateLeaveTypeInput): Promise<LeaveType> {
    return unwrap(presenceClient.POST('/presence/leave-types', { body }))
  },

  update(id: string, body: UpdateLeaveTypeInput): Promise<LeaveType> {
    return unwrap(
      presenceClient.PATCH('/presence/leave-types/{id}', {
        params: { path: { id } },
        body,
      }),
    )
  },

  remove(id: string): Promise<LeaveType> {
    return unwrap(
      presenceClient.DELETE('/presence/leave-types/{id}', {
        params: { path: { id } },
      }),
    )
  },
}
