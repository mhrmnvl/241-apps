import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { landingKeys } from '@/features/landing'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { isConflictError } from '@/shared/api/errorParser'
import { schoolProfileAdminApi } from '../api/schoolProfileAdminApi'
import type {
  AdminSchoolProfile,
  SchoolProfileEditorial,
  SchoolProfileRevision,
} from '../types'

export const schoolProfileKeys = {
  all: ['portal', 'school-profile'] as const,
  admin: () => [...schoolProfileKeys.all, 'admin'] as const,
}

export function activeEditorial(
  response: AdminSchoolProfile,
): SchoolProfileEditorial {
  return response.draft ?? response.published ?? response.defaults
}

export function useSchoolProfileAdminQuery() {
  return useQuery({
    queryKey: schoolProfileKeys.admin(),
    queryFn: () => schoolProfileAdminApi.getProfile(),
  })
}

export function useSchoolProfileMutations() {
  const queryClient = useQueryClient()

  function updateAdminCache(data: AdminSchoolProfile) {
    queryClient.setQueryData(schoolProfileKeys.admin(), data)
  }

  const saveDraftMutation = useMutation({
    mutationFn: ({
      editorial,
      seen,
    }: {
      editorial: SchoolProfileEditorial
      seen: SchoolProfileRevision
    }) => schoolProfileAdminApi.saveDraft(editorial, seen),
    onSuccess: (data) => {
      updateAdminCache(data)
      toast.success('Draf profil madrasah disimpan')
    },
    onError: (error) => {
      toast.error(
        readServiceError(error, 'Gagal menyimpan draf profil madrasah'),
      )
    },
  })

  const publishMutation = useMutation({
    mutationFn: (seen: SchoolProfileRevision) =>
      schoolProfileAdminApi.publish(seen),
    onSuccess: async (data) => {
      updateAdminCache(data)
      toast.success('Profil madrasah berhasil diterbitkan')
      await queryClient.invalidateQueries({
        queryKey: landingKeys.schoolProfile(),
      })
    },
    onError: async (error) => {
      toast.error(readServiceError(error, 'Gagal menerbitkan profil madrasah'))
      if (isConflictError(error)) {
        await queryClient.invalidateQueries({
          queryKey: schoolProfileKeys.admin(),
        })
      }
    },
  })

  const discardMutation = useMutation({
    mutationFn: (seen: SchoolProfileRevision) =>
      schoolProfileAdminApi.discard(seen),
    onSuccess: (data) => {
      updateAdminCache(data)
      toast.success('Perubahan draf dibuang')
    },
    onError: (error) => {
      toast.error(readServiceError(error, 'Gagal membuang perubahan draf'))
    },
  })

  const uploadImageMutation = useMutation({
    mutationFn: (file: File) => schoolProfileAdminApi.uploadImage(file),
    onError: (error) => {
      toast.error(readServiceError(error, 'Gagal mengunggah gambar'))
    },
  })

  return {
    saveDraftMutation,
    publishMutation,
    discardMutation,
    uploadImageMutation,
  }
}
