import {
  useScopedClassrooms,
  type ScopedClassroomOption,
} from '@/features/lookup/classroom'
import { homeroomApi } from '../api/homeroomApi'

export function useHomeroomClassroom(
  fetchClassrooms: (
    semesterId: string,
  ) => Promise<ScopedClassroomOption[]> = homeroomApi.getClassrooms,
  scopeKey = 'homeroom',
  options: { autoSelectSingle?: boolean } = { autoSelectSingle: true },
) {
  return useScopedClassrooms(scopeKey, fetchClassrooms, options)
}
