import { inject, ref } from 'vue'
import { REACHABLE_LANTERNS } from './useReachableLanterns'
import { LANTERN_KEY, LANTERNS } from '@/shared/utils/lanterns'
import { readSavedList, saveList } from '@/shared/utils/savedList'

const NOTICE_MS = 4000
const found = ref<string[]>([])
const notice = ref('')
let timer: ReturnType<typeof setTimeout> | undefined

export function useLanterns() {
  const saved = readSavedList(LANTERN_KEY)
  found.value = LANTERNS.filter((id) => saved.includes(id))
  const reachable = inject(REACHABLE_LANTERNS, ref(null))

  function pick(id: string) {
    if (!found.value.includes(id)) {
      found.value = [...found.value, id]
      saveList(LANTERN_KEY, found.value)
    }
    const targets = reachable.value
    const foundCount = targets?.filter((target) =>
      found.value.includes(target),
    ).length
    notice.value = !targets
      ? 'Lentera ketemu.'
      : foundCount === targets.length
        ? 'Semua lentera ketemu. Capnya menunggu di Ruang jelajah.'
        : `Lentera ${foundCount} dari ${targets.length} ketemu.`
    clearTimeout(timer)
    timer = setTimeout(() => {
      notice.value = ''
    }, NOTICE_MS)
  }

  return { found, notice, pick }
}
