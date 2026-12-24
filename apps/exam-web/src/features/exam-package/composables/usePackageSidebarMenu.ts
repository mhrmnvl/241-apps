import { computed, watch } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import type { MenuSection } from '@mts241alikhlash/web-shared/types/menu.types'
import { examBankApi } from '@/features/exam-bank/api/examBankApi'
import { useExamBankStore } from '@/features/exam-bank/stores/examBankStore'
import type { NamedOption, QuestionScope } from '@/features/exam-bank/types'
import { queryKeys } from '@/shared/queryKeys'

export function extractScopedSubjects(
  scope: QuestionScope | null | undefined,
): NamedOption[] {
  if (!scope || scope.all) return []
  const seen = new Map<string, NamedOption>()
  for (const pair of scope.pairs) {
    if (!seen.has(pair.subjectId)) {
      seen.set(pair.subjectId, {
        id: pair.subjectId,
        name: pair.subjectName?.trim() || '-',
      })
    }
  }
  return [...seen.values()].sort((a, b) =>
    a.name.localeCompare(b.name, 'id', { numeric: true }),
  )
}

export function resolvePackageMenuSections(
  sections: MenuSection[],
  subjects: NamedOption[],
  manageAll: boolean,
): MenuSection[] {
  if (manageAll || subjects.length === 0) return sections
  return sections.map((section) => {
    if (section.key !== 'bank') return section
    return {
      ...section,
      items: section.items.map((item) => {
        if (item.key !== 'exam-packages') return item
        if (subjects.length === 1) {
          return {
            ...item,
            url: `/exam/packages/subjects/${subjects[0].id}`,
          }
        }
        return {
          ...item,
          url: '#',
          items: subjects.map((subject) => ({
            key: `exam-package-subject-${subject.id}`,
            title: subject.name,
            url: `/exam/packages/subjects/${subject.id}`,
            requiredPermission: 'exam-packages.read',
          })),
        }
      }),
    }
  })
}

export function usePackageSidebarMenu(sections: MenuSection[]) {
  const { can } = useRoleGuard()
  const bankStore = useExamBankStore()

  const canReadPackages = computed(() => can('exam-packages.read'))
  const isManager = computed(() => can('exam-questions.manage-all'))

  const scopeQuery = useQuery({
    queryKey: queryKeys.sidebarScope,
    queryFn: () => examBankApi.getScope(),
    enabled: computed(() => canReadPackages.value && !isManager.value),
    staleTime: 2 * 60_000,
  })

  watch(
    () => scopeQuery.data.value,
    (scope) => {
      if (scope) bankStore.scope = scope
    },
    { immediate: true },
  )

  const resolvedMenuSections = computed(() => {
    const scope = scopeQuery.data.value ?? bankStore.scope
    const manageAll = isManager.value || scope?.all === true
    const subjects = extractScopedSubjects(scope)
    return resolvePackageMenuSections(sections, subjects, manageAll)
  })

  return { resolvedMenuSections }
}
