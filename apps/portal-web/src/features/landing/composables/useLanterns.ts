import { computed, ref } from 'vue'
import { LANTERN_KEY, LANTERNS } from '@/shared/utils/lanterns'
import { readSavedList, saveList } from '@/shared/utils/savedList'

const NOTICE_MS = 4000
const found = ref<string[]>([])
const notice = ref('')
let timer: ReturnType<typeof setTimeout> | undefined

export function useLanterns() {
  const saved = readSavedList(LANTERN_KEY)
  found.value = LANTERNS.filter((id) => saved.includes(id))
  const isComplete = computed(() => found.value.length === LANTERNS.length)

  function pick(id: string) {
    if (!found.value.includes(id)) {
      found.value = [...found.value, id]
      saveList(LANTERN_KEY, found.value)
    }
    notice.value = isComplete.value
      ? 'Lima lentera ketemu. Capnya menunggu di Ruang jelajah.'
      : `Lentera ${found.value.length} dari ${LANTERNS.length} ketemu.`
    clearTimeout(timer)
    timer = setTimeout(() => {
      notice.value = ''
    }, NOTICE_MS)
  }

  return { found, notice, pick }
}
