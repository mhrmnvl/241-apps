import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard, useSsoApps } from '@mts241alikhlash/platform/auth'
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { computed, type Ref } from 'vue'
import { queryKeys } from '@/shared/queryKeys'
import { studentGraduationApi } from '../api/studentGraduationApi'

export function useLibraryClearance(classroomId: Ref<string>) {
  const { can } = useRoleGuard()
  const { apps, load } = useSsoApps()
  void load()

  const query = useQuery({
    queryKey: queryKeys.libraryClearance(classroomId),
    queryFn: () => studentGraduationApi.libraryClearance(classroomId.value),
    enabled: computed(
      () =>
        classroomId.value !== '' &&
        can('library-clearance.read') &&
        apps.value.some((app) => app.key === 'library'),
    ),
  })

  const libraryNotes = computed(() => {
    const notes = new Map<string, string>()
    for (const student of query.data.value?.students ?? []) {
      if (student.status === 'CLEAR') continue
      const open = [
        student.activeLoanCount > 0 &&
          `${student.activeLoanCount} buku belum kembali`,
        student.unpaidFineCount > 0 &&
          `denda ${formatRupiah(student.unpaidFineTotalRupiah)} belum dibayar`,
      ].filter(Boolean)
      notes.set(student.studentId, `Perpustakaan: ${open.join(', ')}`)
    }
    return notes
  })

  return { libraryNotes, hasLibraryError: query.isError }
}
