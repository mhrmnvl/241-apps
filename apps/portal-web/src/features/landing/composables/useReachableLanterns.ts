import { computed, type InjectionKey, type Ref } from 'vue'
import { LANTERN_SECTIONS } from '@/shared/utils/lanterns'
import { isSectionFilled } from '../utils/sectionAvailability'
import { usePublicSchoolProfileQuery } from './useLanding'
import { useServedSections } from './useServedSections'

export const REACHABLE_LANTERNS: InjectionKey<Readonly<Ref<string[] | null>>> =
  Symbol('reachable-lanterns')

export function useReachableLanterns() {
  const profile = usePublicSchoolProfileQuery()
  const { filledParts, isLanternContentPending } = useServedSections()
  return computed(() =>
    !profile.data.value || isLanternContentPending.value
      ? null
      : Object.entries(LANTERN_SECTIONS).flatMap(([lantern, section]) =>
          isSectionFilled(section, profile.data.value, filledParts.value)
            ? [lantern]
            : [],
        ),
  )
}
