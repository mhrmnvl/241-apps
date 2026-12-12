import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { publicPostApi } from '../api/publicPostApi'
import type { PublicPostListQuery, PublicPostTypeSlug } from '../types'
import { PUBLIC_POSTS_KEY } from './usePosts'

export function usePublicPostsListQuery(
  query: MaybeRefOrGetter<PublicPostListQuery>,
) {
  const params = computed(() => toValue(query))
  return useQuery({
    queryKey: computed(
      () => [...PUBLIC_POSTS_KEY, 'list', params.value] as const,
    ),
    queryFn: () => publicPostApi.list(params.value),
    staleTime: 30_000,
  })
}

export function usePublicPostDetailQuery(
  type: MaybeRefOrGetter<PublicPostTypeSlug>,
  slug: MaybeRefOrGetter<string>,
) {
  const typeVal = computed(() => toValue(type))
  const slugVal = computed(() => toValue(slug))
  return useQuery({
    queryKey: computed(
      () =>
        [...PUBLIC_POSTS_KEY, 'detail', typeVal.value, slugVal.value] as const,
    ),
    queryFn: () => publicPostApi.getBySlug(typeVal.value, slugVal.value),
    enabled: computed(() => slugVal.value.length > 0),
    retry: false,
    staleTime: 30_000,
  })
}

export function useRelatedPostsQuery(
  type: MaybeRefOrGetter<PublicPostTypeSlug>,
  canonicalSlug: MaybeRefOrGetter<string | null>,
) {
  const typeVal = computed(() => toValue(type))
  const slugVal = computed(() => toValue(canonicalSlug))
  return useQuery({
    queryKey: computed(
      () =>
        [...PUBLIC_POSTS_KEY, 'related', typeVal.value, slugVal.value] as const,
    ),
    queryFn: () => publicPostApi.getRelated(typeVal.value, slugVal.value ?? ''),
    enabled: computed(() => Boolean(slugVal.value)),
    staleTime: 60_000,
  })
}
