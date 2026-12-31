import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { readSavedList, saveList } from '@/shared/utils/savedList'

const STORAGE_KEY = 'portal-comfort'

export const COMFORT_CHOICES = [
  { id: 'large', label: 'Huruf lebih besar' },
  { id: 'spacing', label: 'Jarak huruf lebih longgar' },
  { id: 'contrast', label: 'Warna lebih tegas' },
  { id: 'still', label: 'Hentikan gerakan' },
]

const chosen = ref<string[]>([])
let userCount = 0

export function useComfort() {
  if (userCount === 0) {
    const saved = readSavedList(STORAGE_KEY)
    chosen.value = COMFORT_CHOICES.map(({ id }) => id).filter((id) =>
      saved.includes(id),
    )
  }

  function show() {
    document.documentElement.dataset.comfort = chosen.value.join(' ')
  }

  watch(chosen, (ids) => {
    saveList(STORAGE_KEY, ids)
    show()
  })
  onMounted(() => {
    userCount += 1
    show()
  })
  onBeforeUnmount(() => {
    userCount -= 1
    if (userCount > 0) return
    delete document.documentElement.dataset.comfort
  })

  return { chosen }
}
