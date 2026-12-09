import { referencesApi } from '@/shared/api/referencesApi'
import { clearanceApi } from '../api/clearanceApi'

export const clearanceService = {
  listSemesters: () => referencesApi.listSemesters(),
  listClassrooms: () => referencesApi.listClassrooms(),
  getClassroom: (classroomId: string, semesterId?: string) =>
    clearanceApi.getClassroom(classroomId, semesterId),
}
