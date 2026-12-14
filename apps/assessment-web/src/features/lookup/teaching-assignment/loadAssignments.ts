import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { teachingAssignmentApi } from './api/teachingAssignmentApi'
import type {
  TeachingAssignment,
  TeachingAssignmentQueryParams,
} from './types'

export interface LoadedAssignments {
  rows: TeachingAssignment[]
  total: number
}

export async function loadAssignments(
  query: TeachingAssignmentQueryParams,
): Promise<LoadedAssignments> {
  const { can } = useRoleGuard()
  const maySeeEveryone = can('teaching-assignments.read')

  if (can('teaching-assignments.read-own')) {
    try {
      const mine = await teachingAssignmentApi.listMine({
        classroomId: query.classroomId,
        subjectId: query.subjectId,
        semesterId: query.semesterId,
      })
      if (mine.length > 0 || !maySeeEveryone) {
        return { rows: mine, total: mine.length }
      }
    } catch {
      if (!maySeeEveryone) throw new Error('Tidak ada jadwal mengajar.')
    }
  }

  if (!maySeeEveryone) return { rows: [], total: 0 }

  const rows = await teachingAssignmentApi.listAll(query)
  return { rows, total: rows.length }
}
