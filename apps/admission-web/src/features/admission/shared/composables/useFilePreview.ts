import { ref } from 'vue'
import type { PreviewableFile } from '../types'

export function useFilePreview() {
  const open = ref(false)
  const file = ref<PreviewableFile | null>(null)

  function show(target: PreviewableFile): void {
    file.value = target
    open.value = true
  }

  function close(): void {
    open.value = false
  }

  return { open, file, show, close }
}
