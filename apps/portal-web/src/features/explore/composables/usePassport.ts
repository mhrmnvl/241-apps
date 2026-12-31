import { computed, ref, watch, type Ref } from 'vue'
import { LANTERN_KEY, LANTERNS } from '@/shared/utils/lanterns'
import { readSavedList, saveList } from '@/shared/utils/savedList'
import { STAMPS } from '../data/stamps'

const STORAGE_KEY = 'portal-explorer-stamps'

export function usePassport(
  reachable: Readonly<Ref<string[] | null>> = ref(null),
) {
  const saved = readSavedList(STORAGE_KEY)
  const earned = ref(
    STAMPS.map(({ id }) => id).filter((id) => saved.includes(id)),
  )
  const isFull = computed(() => earned.value.length === STAMPS.length)

  function earn(id: string) {
    if (earned.value.includes(id)) return
    earned.value = [...earned.value, id]
    saveList(STORAGE_KEY, earned.value)
  }

  watch(
    reachable,
    (targets) => {
      const lanterns = readSavedList(LANTERN_KEY)
      if (
        LANTERNS.every((id) => lanterns.includes(id)) ||
        targets?.every((id) => lanterns.includes(id))
      )
        earn('lantern')
    },
    { immediate: true },
  )

  function startOver() {
    earned.value = []
    saveList(STORAGE_KEY, [])
    saveList(LANTERN_KEY, [])
  }

  return { earned, isFull, earn, startOver }
}
