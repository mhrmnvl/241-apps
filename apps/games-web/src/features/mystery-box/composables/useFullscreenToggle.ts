import { onMounted, onUnmounted, ref } from 'vue'

export function useFullscreenToggle() {
  const isFullscreen = ref(false)

  function syncState(): void {
    isFullscreen.value = Boolean(document.fullscreenElement)
  }

  onMounted(() => {
    syncState()
    document.addEventListener('fullscreenchange', syncState)
  })

  onUnmounted(() => {
    document.removeEventListener('fullscreenchange', syncState)
  })

  async function toggle(): Promise<void> {
    try {
      if (document.fullscreenElement) {
        await document.exitFullscreen()
      } else {
        await document.documentElement.requestFullscreen()
      }
    } catch {
      return
    }
  }

  return { isFullscreen, toggle }
}
