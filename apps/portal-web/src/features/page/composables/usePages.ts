import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { pageApi } from '../api/pageApi'
import type {
  CreatePageInput,
  PageVersionInput,
  UpdatePageInput,
} from '../types'
import { queryKeys } from '@/shared/queryKeys'

export const PAGES_KEY = ['portal', 'pages'] as const
export const PUBLIC_PAGE_KEY = ['portal', 'public-page'] as const

async function invalidatePageQueries(
  queryClient: ReturnType<typeof useQueryClient>,
) {
  await Promise.all([
    queryClient.invalidateQueries({ queryKey: PAGES_KEY }),
    queryClient.invalidateQueries({ queryKey: PUBLIC_PAGE_KEY }),
    queryClient.invalidateQueries({
      queryKey: queryKeys.publicNavigation,
    }),
  ])
}

export function usePagesListQuery() {
  return useQuery({
    queryKey: PAGES_KEY,
    queryFn: () => pageApi.list(),
  })
}

export function usePageDetailQuery(id: MaybeRefOrGetter<string | null>) {
  const pageId = computed(() => toValue(id))
  return useQuery({
    queryKey: computed(() => [...PAGES_KEY, 'detail', pageId.value] as const),
    queryFn: () => pageApi.get(pageId.value ?? ''),
    enabled: computed(() => Boolean(pageId.value)),
  })
}

export function usePublicPageQuery(slug: MaybeRefOrGetter<string>) {
  const slugVal = computed(() => toValue(slug))
  return useQuery({
    queryKey: computed(() => [...PUBLIC_PAGE_KEY, slugVal.value] as const),
    queryFn: () => pageApi.getPublic(slugVal.value),
    enabled: computed(() => slugVal.value.length > 0),
    retry: false,
    staleTime: 30_000,
  })
}

export function usePageMutations() {
  const queryClient = useQueryClient()

  const createMutation = useMutation({
    mutationFn: (body: CreatePageInput) => pageApi.create(body),
    onSuccess: async () => {
      await invalidatePageQueries(queryClient)
      toast.success('Halaman disimpan.')
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({ id, body }: { id: string; body: UpdatePageInput }) =>
      pageApi.update(id, body),
    onSuccess: async () => {
      await invalidatePageQueries(queryClient)
      toast.success('Halaman diperbarui.')
    },
  })

  const publishMutation = useMutation({
    mutationFn: ({ id, body }: { id: string; body: PageVersionInput }) =>
      pageApi.publish(id, body),
    onSuccess: async () => {
      await invalidatePageQueries(queryClient)
      toast.success('Halaman diterbitkan.')
    },
  })

  const unpublishMutation = useMutation({
    mutationFn: ({ id, body }: { id: string; body: PageVersionInput }) =>
      pageApi.unpublish(id, body),
    onSuccess: async () => {
      await invalidatePageQueries(queryClient)
      toast.success('Halaman ditarik dari publikasi.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menarik halaman.'))
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => pageApi.remove(id),
    onSuccess: async () => {
      await invalidatePageQueries(queryClient)
      toast.success('Halaman dihapus.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menghapus halaman.'))
    },
  })

  return {
    createMutation,
    updateMutation,
    publishMutation,
    unpublishMutation,
    deleteMutation,
  }
}
