import { onMounted, ref } from 'vue'

export const MOTION_STORAGE_KEY = 'mts241-games-motion-enabled'

const motionEnabled = ref(readStoredMotion())

function readStoredMotion(): boolean {
  if (typeof window === 'undefined') return true
  try {
    const raw = window.localStorage.getItem(MOTION_STORAGE_KEY)
    if (raw === 'off') return false
    return true
  } catch {
    return true
  }
}

export function applyMotionAttribute(enabled: boolean): void {
  if (typeof document === 'undefined') return
  document.documentElement.dataset.gameMotion = enabled ? 'on' : 'off'
}

export function isGameMotionEnabled(): boolean {
  return motionEnabled.value
}

export function useMotionPreference() {
  onMounted(() => {
    motionEnabled.value = readStoredMotion()
    applyMotionAttribute(motionEnabled.value)
  })

  function setMotion(enabled: boolean): void {
    motionEnabled.value = enabled
    applyMotionAttribute(enabled)
    if (typeof window === 'undefined') return
    try {
      window.localStorage.setItem(MOTION_STORAGE_KEY, enabled ? 'on' : 'off')
    } catch {
      return
    }
  }

  function toggleMotion(): boolean {
    setMotion(!motionEnabled.value)
    return motionEnabled.value
  }

  return {
    enabled: motionEnabled,
    setMotion,
    toggleMotion,
  }
}
