import { useQuery } from '@tanstack/vue-query'
import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { usePublicHomepageQuery } from '@/features/homepage/composables/useHomepage'
import { hasHomepageItems } from '@/features/homepage/utils/homepageItems'
import { STORY_KEY, STORY_KINDS } from '@/features/story'
import { WORK_KEY, WORK_KINDS } from '@/features/work'
import { landingApi } from '../api/landingApi'
import { hasAdmissionPart } from '../utils/admissionPart'
import { publicKindPage } from './useKindPages'
import {
  useLibraryTitlesQuery,
  usePublicAdmissionQuery,
  usePublicEmployeeMessagesQuery,
} from './useLanding'

export function useServedSections(enabled: MaybeRefOrGetter<boolean> = true) {
  const homepage = usePublicHomepageQuery(enabled)
  const admission = usePublicAdmissionQuery(enabled)
  const library = useLibraryTitlesQuery(enabled)
  const people = usePublicEmployeeMessagesQuery(enabled)
  const stories = useQuery({
    ...publicKindPage(STORY_KEY, landingApi.getStories, STORY_KINDS[0]),
    enabled: () => toValue(enabled),
  })
  const works = useQuery({
    ...publicKindPage(WORK_KEY, landingApi.getWorks, WORK_KINDS[0]),
    enabled: () => toValue(enabled),
  })
  const filledParts = computed(() => [
    ...(hasHomepageItems(homepage.data.value?.sections) ? ['kabar'] : []),
    ...(hasAdmissionPart(admission.data.value) ? ['ppdb'] : []),
    ...(library.data.value?.length ? ['perpustakaan'] : []),
    ...(people.data.value?.length ? ['guru'] : []),
    ...(stories.data.value?.meta.counts.some(({ total }) => total > 0)
      ? ['cerita']
      : []),
    ...(works.data.value?.meta.counts.some(({ total }) => total > 0)
      ? ['karya']
      : []),
  ])
  const isLanternContentPending = computed(
    () => stories.isPending.value || works.isPending.value,
  )
  const hasLanternContentError = computed(
    () => stories.isLoadingError.value || works.isLoadingError.value,
  )
  return { filledParts, isLanternContentPending, hasLanternContentError }
}
