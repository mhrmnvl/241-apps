<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import {
  EXPLORE_PAGES,
  sectionHref,
} from '@/features/landing/data/landingSections'
import type { ExploreCategory } from '../data/categories'

const props = defineProps<{ category: ExploreCategory }>()

const next = computed(() => {
  const at = EXPLORE_PAGES.findIndex(({ id }) => id === props.category)
  return EXPLORE_PAGES[(at + 1) % EXPLORE_PAGES.length]
})
</script>

<template>
  <nav
    class="category-turn"
    aria-label="Kategori lain"
  >
    <Button
      as-child
      variant="outline"
    >
      <RouterLink :to="sectionHref('kategori')">Semua kategori</RouterLink>
    </Button>
    <Button
      v-if="next"
      as-child
    >
      <RouterLink :to="next.path">Berikutnya: {{ next.label }}</RouterLink>
    </Button>
  </nav>
</template>
