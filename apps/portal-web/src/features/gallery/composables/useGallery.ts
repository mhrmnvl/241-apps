import { computed, toValue, type MaybeRefOrGetter } from 'vue'
import {
  useInfiniteQuery,
  useMutation,
  useQuery,
  useQueryClient,
} from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { hasNextPage } from '@/shared/api/pagination'
import { galleryApi } from '../api/galleryApi'
import type {
  AddAlbumPhotoInput,
  AlbumListQuery,
  AlbumVersionInput,
  CreateAlbumInput,
  PublicAlbumListQuery,
  PublishAlbumInput,
  UpdateAlbumInput,
  UpdateAlbumPhotoInput,
} from '../types'
import { queryKeys } from '@/shared/queryKeys'

export const GALLERY_KEY = ['portal', 'albums'] as const
export const PUBLIC_GALLERY_KEY = ['portal', 'public-albums'] as const

async function invalidateGalleryQueries(
  queryClient: ReturnType<typeof useQueryClient>,
) {
  await Promise.all([
    queryClient.invalidateQueries({ queryKey: GALLERY_KEY }),
    queryClient.invalidateQueries({ queryKey: PUBLIC_GALLERY_KEY }),
    queryClient.invalidateQueries({ queryKey: queryKeys.homepage }),
  ])
}

export function useAlbumsListQuery(query: MaybeRefOrGetter<AlbumListQuery>) {
  const params = computed(() => toValue(query))
  return useQuery({
    queryKey: computed(() => [...GALLERY_KEY, 'list', params.value] as const),
    queryFn: () => galleryApi.list(params.value),
  })
}

export function useAlbumDetailQuery(id: MaybeRefOrGetter<string | null>) {
  const albumId = computed(() => toValue(id))
  return useQuery({
    queryKey: computed(
      () => [...GALLERY_KEY, 'detail', albumId.value] as const,
    ),
    queryFn: () => galleryApi.get(albumId.value ?? ''),
    enabled: computed(() => Boolean(albumId.value)),
  })
}

export function usePublicAlbumsQuery(
  query: MaybeRefOrGetter<PublicAlbumListQuery>,
) {
  const params = computed(() => toValue(query))
  return useQuery({
    queryKey: computed(
      () => [...PUBLIC_GALLERY_KEY, 'list', params.value] as const,
    ),
    queryFn: () => galleryApi.listPublic(params.value),
    staleTime: 30_000,
  })
}

export function usePublicAlbumInfiniteQuery(slug: MaybeRefOrGetter<string>) {
  const slugVal = computed(() => toValue(slug))
  return useInfiniteQuery({
    queryKey: computed(
      () => [...PUBLIC_GALLERY_KEY, 'detail', slugVal.value] as const,
    ),
    initialPageParam: 1,
    queryFn: ({ pageParam }) =>
      galleryApi.getPublicBySlug(slugVal.value, pageParam),
    getNextPageParam: (lastPage) => {
      const { page, total, limit } = lastPage.photos.meta
      return hasNextPage(page, total, limit) ? page + 1 : undefined
    },
    enabled: computed(() => slugVal.value.length > 0),
    retry: false,
    staleTime: 30_000,
  })
}

export function useGalleryMutations() {
  const queryClient = useQueryClient()

  const createMutation = useMutation({
    mutationFn: (body: CreateAlbumInput) => galleryApi.create(body),
    onSuccess: async () => {
      await invalidateGalleryQueries(queryClient)
      toast.success('Album disimpan.')
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({ id, body }: { id: string; body: UpdateAlbumInput }) =>
      galleryApi.update(id, body),
    onSuccess: async () => {
      await invalidateGalleryQueries(queryClient)
      toast.success('Album diperbarui.')
    },
  })

  const addPhotoMutation = useMutation({
    mutationFn: ({ id, body }: { id: string; body: AddAlbumPhotoInput }) =>
      galleryApi.addPhoto(id, body),
    onSuccess: async () => {
      await invalidateGalleryQueries(queryClient)
      toast.success('Foto ditambahkan.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menambahkan foto.'))
    },
  })

  const updatePhotoMutation = useMutation({
    mutationFn: ({
      id,
      photoId,
      body,
    }: {
      id: string
      photoId: string
      body: UpdateAlbumPhotoInput
    }) => galleryApi.updatePhoto(id, photoId, body),
    onSuccess: async () => {
      await invalidateGalleryQueries(queryClient)
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menyimpan keterangan foto.'))
    },
  })

  const reorderPhotosMutation = useMutation({
    mutationFn: ({ id, photoIds }: { id: string; photoIds: string[] }) =>
      galleryApi.reorderPhotos(id, photoIds),
    onSuccess: async () => {
      await invalidateGalleryQueries(queryClient)
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal mengurutkan foto.'))
    },
  })

  const removePhotoMutation = useMutation({
    mutationFn: ({ id, photoId }: { id: string; photoId: string }) =>
      galleryApi.removePhoto(id, photoId),
    onSuccess: async () => {
      await invalidateGalleryQueries(queryClient)
      toast.success('Foto dihapus.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menghapus foto.'))
    },
  })

  const publishMutation = useMutation({
    mutationFn: ({ id, body }: { id: string; body: PublishAlbumInput }) =>
      galleryApi.publish(id, body),
    onSuccess: async () => {
      await invalidateGalleryQueries(queryClient)
      toast.success('Album diterbitkan.')
    },
  })

  const unpublishMutation = useMutation({
    mutationFn: ({ id, body }: { id: string; body: AlbumVersionInput }) =>
      galleryApi.unpublish(id, body),
    onSuccess: async () => {
      await invalidateGalleryQueries(queryClient)
      toast.success('Album dikembalikan ke draf.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menarik album.'))
    },
  })

  const deleteMutation = useMutation({
    mutationFn: (id: string) => galleryApi.remove(id),
    onSuccess: async () => {
      await invalidateGalleryQueries(queryClient)
      toast.success('Album dihapus.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menghapus album.'))
    },
  })

  return {
    createMutation,
    updateMutation,
    addPhotoMutation,
    updatePhotoMutation,
    reorderPhotosMutation,
    removePhotoMutation,
    publishMutation,
    unpublishMutation,
    deleteMutation,
  }
}
