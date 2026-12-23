import {
  academicClient,
  studentClient,
  unwrap,
  unwrapPage,
} from '@/shared/api/clients'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import type {
  Classroom,
  ClassroomStructure,
  ClassroomSupervisor,
  CopyClassroomsPayload,
  CopyClassroomsResult,
  CreateClassroomPayload,
  CreateClassroomStructurePayload,
  CreateClassroomSupervisorPayload,
  MyClassroom,
  UpdateClassroomPayload,
  UpdateClassroomStructurePayload,
  UpdateClassroomSupervisorPayload,
} from '../types'

export const classroomApi = {
  list: (params?: {
    academicYearId?: string
    gradeId?: string
    search?: string
    isActive?: boolean
  }): Promise<Classroom[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<Classroom>(
        academicClient.GET('/classrooms', {
          params: {
            query: {
              page,
              limit,
              ...(params?.academicYearId
                ? { academicYearId: params.academicYearId }
                : {}),
              ...(params?.gradeId ? { gradeId: params.gradeId } : {}),
              ...(params?.search ? { search: params.search } : {}),
              ...(params?.isActive !== undefined
                ? { isActive: params.isActive }
                : {}),
            },
          },
        }),
      ),
    ),

  getById: (id: string): Promise<Classroom> =>
    unwrap<Classroom>(
      academicClient.GET('/classrooms/{id}', {
        params: { path: { id } },
      }),
    ),

  getMyClassroom: (): Promise<MyClassroom | null> =>
    unwrap<MyClassroom | null>(studentClient.GET('/students/me/classroom')),

  create: (body: CreateClassroomPayload): Promise<Classroom> =>
    unwrap<Classroom>(academicClient.POST('/classrooms', { body })),

  update: (id: string, body: UpdateClassroomPayload): Promise<Classroom> =>
    unwrap<Classroom>(
      academicClient.PATCH('/classrooms/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  remove: (id: string): Promise<void> =>
    unwrap<void>(
      academicClient.DELETE('/classrooms/{id}', {
        params: { path: { id } },
      }),
    ),

  copyToAcademicYear: (
    body: CopyClassroomsPayload,
  ): Promise<CopyClassroomsResult> =>
    unwrap<CopyClassroomsResult>(
      academicClient.POST('/classrooms/copy', { body }),
    ),

  listSupervisors: (params?: {
    classroomId?: string
    semesterId?: string
  }): Promise<ClassroomSupervisor[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<ClassroomSupervisor>(
        academicClient.GET('/classroom-supervisors', {
          params: {
            query: {
              page,
              limit,
              ...(params?.classroomId
                ? { classroomId: params.classroomId }
                : {}),
              ...(params?.semesterId ? { semesterId: params.semesterId } : {}),
            },
          },
        }),
      ),
    ),

  createSupervisor: (
    body: CreateClassroomSupervisorPayload,
  ): Promise<ClassroomSupervisor> =>
    unwrap<ClassroomSupervisor>(
      academicClient.POST('/classroom-supervisors', { body }),
    ),

  updateSupervisor: (
    id: string,
    body: UpdateClassroomSupervisorPayload,
  ): Promise<ClassroomSupervisor> =>
    unwrap<ClassroomSupervisor>(
      academicClient.PATCH('/classroom-supervisors/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  listStructures: (params?: {
    classroomId?: string
    semesterId?: string
  }): Promise<ClassroomStructure[]> =>
    fetchAllPages((page, limit) =>
      unwrapPage<ClassroomStructure>(
        academicClient.GET('/classroom-structures', {
          params: {
            query: {
              page,
              limit,
              ...(params?.classroomId
                ? { classroomId: params.classroomId }
                : {}),
              ...(params?.semesterId ? { semesterId: params.semesterId } : {}),
            },
          },
        }),
      ),
    ),

  createStructure: (
    body: CreateClassroomStructurePayload,
  ): Promise<ClassroomStructure> =>
    unwrap<ClassroomStructure>(
      academicClient.POST('/classroom-structures', { body }),
    ),

  updateStructure: (
    id: string,
    body: UpdateClassroomStructurePayload,
  ): Promise<ClassroomStructure> =>
    unwrap<ClassroomStructure>(
      academicClient.PATCH('/classroom-structures/{id}', {
        params: { path: { id } },
        body,
      }),
    ),
}
