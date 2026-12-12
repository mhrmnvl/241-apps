import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { getPortalErrorMessage } from '@/shared/api/errorParser'
import { pageApi } from '../api/pageApi'
import type { CreateNavItemInput, UpdateNavItemInput } from '../types'

export const NAVIGATION_KEY = ['portal', 'navigation'] as const
export const PUBLIC_NAVIGATION_KEY = ['portal', 'public-navigation'] as const

async function invalidateNavigation(
  queryClient: ReturnType<typeof useQueryClient>,
) {
  await Promise.all([
    queryClient.invalidateQueries({ queryKey: NAVIGATION_KEY }),
    queryClient.invalidateQueries({ queryKey: PUBLIC_NAVIGATION_KEY }),
  ])
}

export function useNavigationListQuery() {
  return useQuery({
    queryKey: NAVIGATION_KEY,
    queryFn: async () => {
      const items = await pageApi.listNavigation()
      return [...items].sort((a, b) => a.displayOrder - b.displayOrder)
    },
  })
}

export function usePublicNavigationQuery() {
  return useQuery({
    queryKey: PUBLIC_NAVIGATION_KEY,
    queryFn: () => pageApi.listPublicNavigation(),
    staleTime: 60_000,
  })
}

export function useNavigationMutations() {
  const queryClient = useQueryClient()

  const createMutation = useMutation({
    mutationFn: (body: CreateNavItemInput) => pageApi.createNavItem(body),
    onSuccess: async () => {
      await invalidateNavigation(queryClient)
      toast.success('Menu ditambahkan.')
    },
    onError: (err: unknown) => {
      toast.error(getPortalErrorMessage(err, 'Gagal menambah menu.'))
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({ id, body }: { id: string; body: UpdateNavItemInput }) =>
      pageApi.updateNavItem(id, body),
    onSuccess: async () => {
      await invalidateNavigation(queryClient)
    },
    onError: (err: unknown) => {
      toast.error(getPortalErrorMessage(err, 'Gagal memperbarui menu.'))
    },
  })

  const reorderMutation = useMutation({
    mutationFn: (itemIds: string[]) => pageApi.reorderNavItems(itemIds),
    onSuccess: async () => {
      await invalidateNavigation(queryClient)
    },
    onError: (err: unknown) => {
      toast.error(getPortalErrorMessage(err, 'Gagal mengubah urutan menu.'))
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => pageApi.removeNavItem(id),
    onSuccess: async () => {
      await invalidateNavigation(queryClient)
      toast.success('Menu dihapus.')
    },
    onError: (err: unknown) => {
      toast.error(getPortalErrorMessage(err, 'Gagal menghapus menu.'))
    },
  })

  return {
    createMutation,
    updateMutation,
    reorderMutation,
    deleteMutation,
  }
}
