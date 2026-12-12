import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { referenceQueryKey } from '@mts241alikhlash/platform/reference-data'
import { getPortalErrorMessage } from '@/shared/api/errorParser'
import { taxonomyApi } from '../api/taxonomyApi'
import type {
  CreateCategoryInput,
  CreateTagInput,
  UpdateCategoryInput,
  UpdateTagInput,
} from '../types'

export const CATEGORIES_KEY = ['portal', 'categories'] as const
export const PUBLIC_CATEGORIES_KEY = ['portal', 'public-categories'] as const
export const TAGS_KEY = ['portal', 'tags'] as const
export const PUBLIC_TAGS_KEY = ['portal', 'public-tags'] as const

async function invalidateCategoryQueries(
  queryClient: ReturnType<typeof useQueryClient>,
) {
  await Promise.all([
    queryClient.invalidateQueries({ queryKey: CATEGORIES_KEY }),
    queryClient.invalidateQueries({ queryKey: PUBLIC_CATEGORIES_KEY }),
    queryClient.invalidateQueries({
      queryKey: referenceQueryKey('portalCategories'),
    }),
    queryClient.invalidateQueries({
      queryKey: referenceQueryKey('portalPublicCategories'),
    }),
  ])
}

export function useCategoriesQuery(enabled: MaybeRefOrGetter<boolean> = true) {
  return useQuery({
    queryKey: CATEGORIES_KEY,
    queryFn: () => taxonomyApi.listCategories(),
    enabled: () => toValue(enabled),
    staleTime: 60_000,
  })
}

export function usePublicCategoriesQuery(
  enabled: MaybeRefOrGetter<boolean> = true,
) {
  return useQuery({
    queryKey: PUBLIC_CATEGORIES_KEY,
    queryFn: () => taxonomyApi.listPublicCategories(),
    enabled: () => toValue(enabled),
    staleTime: 60_000,
  })
}

export function useCategoryMutations() {
  const queryClient = useQueryClient()

  const createMutation = useMutation({
    mutationFn: (body: CreateCategoryInput) => taxonomyApi.createCategory(body),
    onSuccess: async () => {
      await invalidateCategoryQueries(queryClient)
      toast.success('Kategori ditambahkan.')
    },
    onError: (err: unknown) => {
      toast.error(getPortalErrorMessage(err, 'Gagal menambah kategori.'))
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateCategoryInput }) =>
      taxonomyApi.updateCategory(id, data),
    onSuccess: async () => {
      await invalidateCategoryQueries(queryClient)
      toast.success('Kategori diperbarui.')
    },
    onError: (err: unknown) => {
      toast.error(getPortalErrorMessage(err, 'Gagal memperbarui kategori.'))
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => taxonomyApi.deleteCategory(id),
    onSuccess: async () => {
      await invalidateCategoryQueries(queryClient)
      toast.success('Kategori dihapus.')
    },
    onError: (err: unknown) => {
      toast.error(getPortalErrorMessage(err, 'Gagal menghapus kategori.'))
    },
  })

  return { createMutation, updateMutation, deleteMutation }
}

export function useTagsQuery(search?: MaybeRefOrGetter<string | undefined>) {
  const searchTerm = computed(() => toValue(search)?.trim() ?? '')
  return useQuery({
    queryKey: computed(() => [...TAGS_KEY, searchTerm.value] as const),
    queryFn: () => taxonomyApi.listTags(searchTerm.value || undefined),
    staleTime: 60_000,
  })
}

export function usePublicTagsQuery() {
  return useQuery({
    queryKey: PUBLIC_TAGS_KEY,
    queryFn: () => taxonomyApi.listPublicTags(),
    staleTime: 60_000,
  })
}

export function useTagMutations() {
  const queryClient = useQueryClient()

  async function invalidateTags() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: TAGS_KEY }),
      queryClient.invalidateQueries({ queryKey: PUBLIC_TAGS_KEY }),
    ])
  }

  const createMutation = useMutation({
    mutationFn: (body: CreateTagInput) => taxonomyApi.createTag(body),
    onSuccess: async () => {
      await invalidateTags()
      toast.success('Tag ditambahkan.')
    },
    onError: (err: unknown) => {
      toast.error(getPortalErrorMessage(err, 'Gagal menambah tag.'))
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateTagInput }) =>
      taxonomyApi.updateTag(id, data),
    onSuccess: async () => {
      await invalidateTags()
      toast.success('Tag diperbarui.')
    },
    onError: (err: unknown) => {
      toast.error(getPortalErrorMessage(err, 'Gagal memperbarui tag.'))
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => taxonomyApi.deleteTag(id),
    onSuccess: async () => {
      await invalidateTags()
      toast.success('Tag dihapus.')
    },
    onError: (err: unknown) => {
      toast.error(getPortalErrorMessage(err, 'Gagal menghapus tag.'))
    },
  })

  return { createMutation, updateMutation, deleteMutation }
}
