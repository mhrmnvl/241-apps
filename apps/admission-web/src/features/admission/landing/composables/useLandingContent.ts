import { useQuery } from '@tanstack/vue-query'
import { computed } from 'vue'
import { publicApiUrl } from '@/shared/api/clients'
import { admissionKeys } from '../../shared/queryKeys'
import {
  getLandingDraftSections,
  getPublishedLanding,
} from '../api/landingPublicApi'
import type { LandingImageRef } from '../types'

export function imageUrl(ref: LandingImageRef): string {
  if ('src' in ref) return ref.src
  return publicApiUrl(`/admissions/landing/images/${ref.imageId}`)
}

export function useLandingContent(mode: 'published' | 'draft' = 'published') {
  const query = useQuery({
    queryKey:
      mode === 'draft'
        ? admissionKeys.landingAdmin.draftPreview()
        : admissionKeys.public.publishedLanding(),
    queryFn: mode === 'draft' ? getLandingDraftSections : getPublishedLanding,
    staleTime: mode === 'draft' ? 0 : 5 * 60_000,
    retry: false,
  })

  const ready = computed(() => !query.isPending.value)
  const error = computed(() => query.isError.value)
  const content = computed(() => query.data.value ?? null)

  return { content, ready, error, refetch: query.refetch }
}
