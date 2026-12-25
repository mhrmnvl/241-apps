import { computed, ref } from 'vue'
import { storeToRefs } from 'pinia'
import { useRouter } from 'vue-router'
import { useRoleGuard } from '../../auth'
import { profileService } from '../services/profileService'
import { useProfileStore } from '../stores/profileStore'
import { useProfileTarget } from './useProfileTarget'

export const PROFILE_TABS = {
  personal: { label: 'Data Diri', action: 'Ubah Data Diri' },
  address: { label: 'Alamat', action: 'Ubah Alamat' },
  security: { label: 'Keamanan', action: null },
} as const

export type ProfileTab = keyof typeof PROFILE_TABS

export function useProfileView() {
  const router = useRouter()
  const { can } = useRoleGuard()
  const { userId, isOwnProfile, editRoute } = useProfileTarget()
  const { loading, profile, isUploadingPhoto } = storeToRefs(useProfileStore())

  const activeTab = ref<ProfileTab>('personal')
  const showEditAddress = ref(false)

  const tab = computed(() => PROFILE_TABS[activeTab.value])
  const editAction = computed(() =>
    can('users.update') ? tab.value.action : null,
  )

  const initials = computed(
    () =>
      (profile.value?.name ?? '')
        .split(' ')
        .slice(0, 2)
        .map((word) => word.charAt(0))
        .join('')
        .toUpperCase() || '?',
  )

  const profileSubtitle = computed(() => {
    const identity = profile.value?.schoolIdentity
    if (identity?.className && !identity.primaryPosition) {
      return `Siswa Kelas ${identity.className}`
    }
    return identity?.primaryPosition ?? '-'
  })

  const reloadProfile = () => profileService.fetchProfile(userId.value)

  function startEdit() {
    if (activeTab.value === 'personal') void router.push(editRoute.value)
    else showEditAddress.value = true
  }

  return {
    activeTab,
    tab,
    editAction,
    startEdit,
    showEditAddress,
    loading,
    profile,
    initials,
    profileSubtitle,
    userId,
    isOwnProfile,
    isUploadingPhoto,
    reloadProfile,
    setPhoto: profileService.setPhoto,
    clearPhoto: profileService.clearPhoto,
  }
}
