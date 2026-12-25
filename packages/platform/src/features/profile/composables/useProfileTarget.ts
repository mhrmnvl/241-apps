import { computed } from 'vue'
import { useRoute } from 'vue-router'

export function useProfileTarget() {
  const route = useRoute()

  const userId = computed(() =>
    typeof route.params.id === 'string' ? route.params.id : undefined,
  )
  const isOwnProfile = computed(() => !userId.value)
  const viewRoute = computed(() =>
    isOwnProfile.value
      ? { name: 'profile-view' }
      : { name: 'profile-other-view', params: route.params },
  )
  const editRoute = computed(() =>
    isOwnProfile.value
      ? { name: 'profile-edit' }
      : { name: 'profile-other-edit', params: route.params },
  )

  return { userId, isOwnProfile, viewRoute, editRoute }
}
