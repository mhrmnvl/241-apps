import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { computed } from 'vue'
import type { ComputedRef } from 'vue'
import { toast } from 'vue-sonner'
import { admissionKeys } from '../../shared/queryKeys'
import {
  createAnnouncement,
  deleteAnnouncement,
  listAnnouncements,
  publishAnnouncement,
  updateAnnouncement,
} from '../api/announcementApi'
import type { AnnouncementFormPayload, AnnouncementListQuery } from '../types'

export function useAnnouncementList(
  queryParams: ComputedRef<AnnouncementListQuery>,
) {
  const queryClient = useQueryClient()

  const listQuery = useQuery({
    queryKey: computed(() =>
      admissionKeys.announcements.list({
        isPublished: queryParams.value.isPublished,
        waveId: queryParams.value.waveId,
        search: queryParams.value.search,
        page: queryParams.value.page,
        limit: queryParams.value.limit,
      }),
    ),
    queryFn: () => listAnnouncements(queryParams.value),
  })

  function invalidate(): Promise<void> {
    return queryClient.invalidateQueries({
      queryKey: admissionKeys.announcements.all,
    })
  }

  const saveMutation = useMutation({
    mutationFn: async (input: {
      id: string | null
      payload: AnnouncementFormPayload
    }) =>
      input.id
        ? updateAnnouncement(input.id, {
            title: input.payload.title,
            content: input.payload.content,
            waveId: input.payload.waveId,
          })
        : createAnnouncement({
            title: input.payload.title,
            content: input.payload.content,
            waveId: input.payload.waveId,
          }),
    onSuccess: async (_data, input) => {
      await invalidate()
      toast.success(
        input.id
          ? 'Pengumuman berhasil diperbarui.'
          : 'Pengumuman berhasil dibuat.',
      )
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menyimpan pengumuman.'))
    },
  })

  const publishMutation = useMutation({
    mutationFn: publishAnnouncement,
    onSuccess: async () => {
      await invalidate()
      toast.success('Pengumuman berhasil diterbitkan.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menerbitkan pengumuman.'))
    },
  })

  const deleteMutation = useMutation({
    mutationFn: deleteAnnouncement,
    onSuccess: async () => {
      await invalidate()
      toast.success('Pengumuman berhasil dihapus.')
    },
    onError: (err: unknown) => {
      toast.error(readServiceError(err, 'Gagal menghapus pengumuman.'))
    },
  })

  return {
    listQuery,
    saveAnnouncement: (id: string | null, payload: AnnouncementFormPayload) =>
      saveMutation.mutateAsync({ id, payload }),
    isSaving: saveMutation.isPending,
    publish: (id: string) => publishMutation.mutateAsync(id),
    remove: (id: string) => deleteMutation.mutateAsync(id),
    isActing: computed(
      () => publishMutation.isPending.value || deleteMutation.isPending.value,
    ),
  }
}
