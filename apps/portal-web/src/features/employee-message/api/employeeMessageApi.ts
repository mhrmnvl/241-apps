import { portalClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  PublishBody,
  PublishingListQuery,
  VersionBody,
} from '@/features/publishing'
import type {
  CreateEmployeeMessageBody,
  EmployeeMessageAdmin,
  MessageEmployee,
  UpdateEmployeeMessageBody,
} from '../types'

export const employeeMessageApi = {
  list(query: PublishingListQuery) {
    return unwrapPage<EmployeeMessageAdmin>(
      portalClient.GET('/portal/employee-messages', { params: { query } }),
    )
  },

  get(id: string): Promise<EmployeeMessageAdmin> {
    return unwrap(
      portalClient.GET('/portal/employee-messages/{id}', {
        params: { path: { id } },
      }),
    )
  },

  listEmployees(): Promise<MessageEmployee[]> {
    return unwrap(portalClient.GET('/portal/employee-messages/employees'))
  },

  create(body: CreateEmployeeMessageBody): Promise<EmployeeMessageAdmin> {
    return unwrap(portalClient.POST('/portal/employee-messages', { body }))
  },

  update(
    id: string,
    { version, message }: UpdateEmployeeMessageBody,
  ): Promise<EmployeeMessageAdmin> {
    return unwrap(
      portalClient.PATCH('/portal/employee-messages/{id}', {
        params: { path: { id } },
        body: { version, message },
      }),
    )
  },

  publish(id: string, body: PublishBody): Promise<EmployeeMessageAdmin> {
    return unwrap(
      portalClient.POST('/portal/employee-messages/{id}/publish', {
        params: { path: { id } },
        body,
      }),
    )
  },

  unpublish(id: string, body: VersionBody): Promise<EmployeeMessageAdmin> {
    return unwrap(
      portalClient.POST('/portal/employee-messages/{id}/unpublish', {
        params: { path: { id } },
        body,
      }),
    )
  },

  archive(id: string, body: VersionBody): Promise<EmployeeMessageAdmin> {
    return unwrap(
      portalClient.POST('/portal/employee-messages/{id}/archive', {
        params: { path: { id } },
        body,
      }),
    )
  },

  restore(id: string): Promise<EmployeeMessageAdmin> {
    return unwrap(
      portalClient.POST('/portal/employee-messages/{id}/restore', {
        params: { path: { id } },
      }),
    )
  },

  async remove(id: string): Promise<void> {
    await unwrap(
      portalClient.DELETE('/portal/employee-messages/{id}', {
        params: { path: { id } },
      }),
    )
  },
}
