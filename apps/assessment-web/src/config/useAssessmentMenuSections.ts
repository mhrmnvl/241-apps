import { computed } from 'vue'
import type {
  MenuItem,
  MenuSection,
} from '@mts241alikhlash/web-shared/types/menu.types'
import { menuSections } from './menuConfig'
import { useCocurricularSidebarMenu } from '@/features/assessment/cocurricular/composables/useCocurricularSidebarMenu'
import { useExtracurricularSidebarMenu } from '@/features/assessment/extracurricular/composables/useExtracurricularSidebarMenu'
import { useHomeroomSidebarMenu } from '@/features/assessment/homeroom/composables/useHomeroomSidebarMenu'
import { useTeachingSidebarMenu } from '@/features/assessment/teaching'

export function useAssessmentMenuSections() {
  const { teachingSection } = useTeachingSidebarMenu()
  const { homeroomMenuItem } = useHomeroomSidebarMenu()
  const { cocurricularMenuItem } = useCocurricularSidebarMenu()
  const { extracurricularMenuItem } = useExtracurricularSidebarMenu()

  const additionalDutiesSection = computed<MenuSection | null>(() => {
    const items = [
      extracurricularMenuItem.value,
      cocurricularMenuItem.value,
      homeroomMenuItem.value,
    ].filter((item): item is MenuItem => item !== null)
    if (items.length === 0) return null
    return {
      key: 'additional-duties',
      label: 'Tugas Tambahan',
      items,
    }
  })

  const resolvedMenuSections = computed(() => {
    const dynamic = [
      teachingSection.value,
      additionalDutiesSection.value,
    ].filter((section): section is MenuSection => section !== null)
    if (dynamic.length === 0) return menuSections
    const [first, ...rest] = menuSections
    return first ? [first, ...dynamic, ...rest] : [...dynamic]
  })

  return resolvedMenuSections
}
