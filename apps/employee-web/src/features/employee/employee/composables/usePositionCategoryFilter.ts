import { computed, ref, type Ref } from 'vue'
import type { Position } from '../../position/types'
import type { PositionCategoryRef } from '../types'

export function usePositionCategoryFilter(positions: Ref<Position[]>) {
  const categoryId = ref('')

  const categoryOptions = computed(() => {
    const map = new Map<string, PositionCategoryRef>()
    for (const p of positions.value) {
      if (p.category) map.set(p.category.id, p.category)
    }
    return [...map.values()]
  })

  const filteredPositions = computed(() => {
    if (!categoryId.value) return positions.value
    return positions.value.filter((p) => p.category?.id === categoryId.value)
  })

  return { categoryId, categoryOptions, filteredPositions }
}
