import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toValue, type MaybeRefOrGetter } from 'vue'
import { toast } from 'vue-sonner'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { homepageApi } from '../api/homepageApi'
import type { UpdateHomepageSectionInput } from '../types'

export const homepageKeys = {
  all: ['portal', 'homepage'] as const,
  public: () => [...homepageKeys.all, 'public'] as const,
  sections: () => [...homepageKeys.all, 'sections'] as const,
}

export function usePublicHomepageQuery(
  enabled: MaybeRefOrGetter<boolean> = true,
) {
  return useQuery({
    queryKey: homepageKeys.public(),
    queryFn: () => homepageApi.getPublic(),
    enabled: () => toValue(enabled),
  })
}

export function useHomepageSectionsQuery() {
  return useQuery({
    queryKey: homepageKeys.sections(),
    queryFn: () => homepageApi.getSections(),
  })
}

export function useUpdateHomepageSectionMutation() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: ({
      key,
      body,
    }: {
      key: string
      body: UpdateHomepageSectionInput
    }) => homepageApi.updateSection(key, body),
    onSuccess: async () => {
      toast.success('Pengaturan seksi beranda disimpan')
      await queryClient.invalidateQueries({ queryKey: homepageKeys.all })
    },
    onError: (error) => {
      toast.error(readServiceError(error, 'Gagal menyimpan pengaturan beranda'))
    },
  })
}
