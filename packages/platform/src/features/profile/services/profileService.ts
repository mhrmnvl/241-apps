import { useProfileStore } from '../stores/profileStore'
import { profileApi } from '../api/profileApi'
import { profileConfig } from '../config'
import { toast } from 'vue-sonner'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { addressApi } from '../../address'
import { useAuthStore } from '../../auth'
import type { AuthUser } from '../../auth'
import type { ProfileRecord, ProfileUpdatePayload } from '../types'

const MAX_PHOTO_BYTES = 5 * 1024 * 1024

async function loadPrimaryAddress(userId?: string) {
  try {
    const addresses = userId
      ? await addressApi.getAddressesByUserId(userId)
      : await addressApi.getMyAddresses()
    return (
      addresses.find((address) => address.isPrimary) ?? addresses[0] ?? null
    )
  } catch {
    return null
  }
}

async function loadSchoolIdentity(isOwnProfile: boolean) {
  try {
    const provider = profileConfig.value.schoolIdentityProvider
    return (await provider?.({ isOwnProfile })) ?? null
  } catch {
    return null
  }
}

function patchSignedInUser(changes: Partial<AuthUser>) {
  const authStore = useAuthStore()
  if (authStore.user) authStore.setUser({ ...authStore.user, ...changes })
}

async function changePhoto(
  request: () => Promise<ProfileRecord>,
  text: { done: string; failed: string; reason: string },
) {
  const store = useProfileStore()
  store.isUploadingPhoto = true
  try {
    const { avatarUrl } = await request()
    if (store.profile) store.profile = { ...store.profile, avatarUrl }
    patchSignedInUser({ avatarUrl })
    toast.success('Berhasil', { description: text.done })
  } catch (err) {
    toast.error(text.failed, {
      description: readServiceError(err, text.reason),
    })
  } finally {
    store.isUploadingPhoto = false
  }
}

export const profileService = {
  fetchProfile: async (userId?: string) => {
    const store = useProfileStore()
    store.loading = true
    try {
      const [profile, address, schoolIdentity] = await Promise.all([
        userId
          ? profileApi.getProfileByUserId(userId)
          : profileApi.getMyProfile(),
        loadPrimaryAddress(userId),
        loadSchoolIdentity(!userId),
      ])
      store.profile = { ...profile, address, schoolIdentity }
    } catch (err) {
      store.profile = null
      toast.error('Gagal memuat data profil', {
        description: readServiceError(
          err,
          'Terjadi kesalahan saat mengambil data.',
        ),
      })
    } finally {
      store.loading = false
    }
  },

  updateProfile: async (payload: ProfileUpdatePayload, userId?: string) => {
    const store = useProfileStore()
    store.isSaving = true
    try {
      if (userId) {
        await profileApi.updateProfileByUserId(userId, payload)
      } else {
        const { name } = await profileApi.updateMyProfile(payload)
        patchSignedInUser({ name })
      }
      toast.success('Berhasil', {
        description: 'Data diri berhasil diperbarui',
      })
      return true
    } catch (err) {
      toast.error('Gagal memperbarui profil', {
        description: readServiceError(
          err,
          'Terjadi kesalahan saat menyimpan data.',
        ),
      })
      return false
    } finally {
      store.isSaving = false
    }
  },

  setPhoto: async (file: File) => {
    if (file.size > MAX_PHOTO_BYTES) {
      toast.error('Ukuran foto melebihi batas maksimal 5 MB.')
      return
    }
    await changePhoto(() => profileApi.setMyPhoto(file), {
      done: 'Foto profil diperbarui',
      failed: 'Gagal mengunggah foto profil',
      reason: 'Terjadi kesalahan saat mengunggah foto.',
    })
  },

  clearPhoto: () =>
    changePhoto(profileApi.clearMyPhoto, {
      done: 'Foto profil dihapus',
      failed: 'Gagal menghapus foto profil',
      reason: 'Terjadi kesalahan saat menghapus foto.',
    }),
}
