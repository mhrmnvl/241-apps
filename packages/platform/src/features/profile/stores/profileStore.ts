import { defineStore } from 'pinia'
import { ref } from 'vue'
import type { ProfileDetail } from '../types'

export const useProfileStore = defineStore('profile', () => {
  const loading = ref(false)
  const profile = ref<ProfileDetail | null>(null)
  const isSaving = ref(false)
  const isUploadingPhoto = ref(false)

  return { loading, profile, isSaving, isUploadingPhoto }
})
