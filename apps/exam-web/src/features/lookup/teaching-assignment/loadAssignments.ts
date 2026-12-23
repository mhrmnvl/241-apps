import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { teachingAssignmentApi } from './api/teachingAssignmentApi'
import type { TeachingAssignment, TeachingAssignmentQueryParams } from './types'

export interface LoadedAssignments {
  rows: TeachingAssignment[]
  total: number
}

export async function loadAssignments(
  filters: Omit<TeachingAssignmentQueryParams, 'page' | 'limit'>,
): Promise<LoadedAssignments> {
  const { can } = useRoleGuard()
  const maySeeEveryone = can('teaching-assignments.read')

  if (can('teaching-assignments.read-own')) {
    try {
      const rows = await fetchAllPages((page, limit) =>
        teachingAssignmentApi.getMyTeachingAssignments({
          ...filters,
          page,
          limit,
        }),
      )
      if (rows.length > 0 || !maySeeEveryone) {
        return { rows, total: rows.length }
      }
    } catch {
      if (!maySeeEveryone) throw new Error('Tidak ada jadwal mengajar.')
    }
  }

  if (!maySeeEveryone) return { rows: [], total: 0 }

  const rows = await fetchAllPages((page, limit) =>
    teachingAssignmentApi.getTeachingAssignments({ ...filters, page, limit }),
  )
  return { rows, total: rows.length }
}
