import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { postApi } from '../api/postApi'
import type {
  CreatePostInput,
  PinPostInput,
  PostListQuery,
  PublishPostInput,
  UpdatePostInput,
  VersionInput,
} from '../types'
import { queryKeys } from '@/shared/queryKeys'

export const POSTS_KEY = ['portal', 'posts'] as const
export const PUBLIC_POSTS_KEY = ['portal', 'public-posts'] as const

async function invalidatePostQueries(
  queryClient: ReturnType<typeof useQueryClient>,
) {
  await Promise.all([
    queryClient.invalidateQueries({ queryKey: POSTS_KEY }),
    queryClient.invalidateQueries({ queryKey: PUBLIC_POSTS_KEY }),
    queryClient.invalidateQueries({ queryKey: queryKeys.homepage }),
  ])
}

export function usePostsListQuery(query: MaybeRefOrGetter<PostListQuery>) {
  const params = computed(() => toValue(query))
  return useQuery({
    queryKey: computed(() => [...POSTS_KEY, 'list', params.value] as const),
    queryFn: () => postApi.list(params.value),
  })
}

export function usePostDetailQuery(id: MaybeRefOrGetter<string | null>) {
  const postId = computed(() => toValue(id))
  return useQuery({
    queryKey: computed(() => [...POSTS_KEY, 'detail', postId.value] as const),
    queryFn: () => postApi.get(postId.value ?? ''),
    enabled: computed(() => Boolean(postId.value)),
  })
}

export function usePostMutations() {
  const queryClient = useQueryClient()

  const createMutation = useMutation({
    mutationFn: (body: CreatePostInput) => postApi.create(body),
    onSuccess: async () => {
      await invalidatePostQueries(queryClient)
      toast.success('Draf disimpan.')
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({ id, body }: { id: string; body: UpdatePostInput }) =>
      postApi.update(id, body),
    onSuccess: async () => {
      await invalidatePostQueries(queryClient)
      toast.success('Perubahan disimpan.')
    },
  })

  const publishMutation = useMutation({
    mutationFn: ({ id, body }: { id: string; body: PublishPostInput }) =>
      postApi.publish(id, body),
    onSuccess: async (post) => {
      await invalidatePostQueries(queryClient)
      toast.success(
        post.status === 'SCHEDULED'
          ? 'Konten dijadwalkan terbit.'
          : 'Konten diterbitkan.',
      )
    },
  })

  const unpublishMutation = useMutation({
    mutationFn: ({ id, body }: { id: string; body: VersionInput }) =>
      postApi.unpublish(id, body),
    onSuccess: async () => {
      await invalidatePostQueries(queryClient)
      toast.success('Konten dikembalikan ke draf.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menarik konten.'))
    },
  })

  const archiveMutation = useMutation({
    mutationFn: ({ id, body }: { id: string; body: VersionInput }) =>
      postApi.archive(id, body),
    onSuccess: async () => {
      await invalidatePostQueries(queryClient)
      toast.success('Konten diarsipkan.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal mengarsipkan konten.'))
    },
  })

  const pinMutation = useMutation({
    mutationFn: ({ id, body }: { id: string; body: PinPostInput }) =>
      postApi.pin(id, body),
    onSuccess: async (post) => {
      await invalidatePostQueries(queryClient)
      toast.success(post.pinnedAt ? 'Konten disematkan.' : 'Semat dilepas.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal mengubah status semat.'))
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => postApi.remove(id),
    onSuccess: async () => {
      await invalidatePostQueries(queryClient)
      toast.success('Konten dipindahkan ke tempat sampah.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menghapus konten.'))
    },
  })

  const restoreMutation = useMutation({
    mutationFn: (id: string) => postApi.restore(id),
    onSuccess: async () => {
      await invalidatePostQueries(queryClient)
      toast.success('Konten dipulihkan ke draf.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal memulihkan konten.'))
    },
  })

  return {
    createMutation,
    updateMutation,
    publishMutation,
    unpublishMutation,
    archiveMutation,
    pinMutation,
    deleteMutation,
    restoreMutation,
  }
}
