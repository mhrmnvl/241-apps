<script setup lang="ts">
import { computed, defineAsyncComponent, inject } from 'vue'
import { REACHABLE_LANTERNS } from '@/features/landing/composables/useReachableLanterns'
import LandingInnerHead from '@/features/landing/components/LandingInnerHead.vue'
import {
  EXPLORE_PAGES,
  sectionHref,
} from '@/features/landing/data/landingSections'
import CategoryTurn from '../components/CategoryTurn.vue'
import { usePassport } from '../composables/usePassport'
import type { ExploreCategory } from '../data/categories'
import { CATEGORY_DRAWINGS } from '../data/categoryDrawings'
import '../styles/explore.css'

const props = defineProps<{ category: ExploreCategory }>()

const ZONES = {
  daily: defineAsyncComponent(() => import('../components/DailyZone.vue')),
  learn: defineAsyncComponent(() => import('../components/LearnZone.vue')),
  games: defineAsyncComponent(() => import('../components/PlayZone.vue')),
  read: defineAsyncComponent(() => import('../components/ReadZone.vue')),
  class: defineAsyncComponent(() => import('../components/ClassZone.vue')),
}
const MakeZone = defineAsyncComponent(
  () => import('../components/MakeZone.vue'),
)
const PlayCorner = defineAsyncComponent(
  () => import('../components/PlayCorner.vue'),
)

const title = computed(
  () => EXPLORE_PAGES.find(({ id }) => id === props.category)?.label ?? '',
)
const { isFull, earn } = usePassport(inject(REACHABLE_LANTERNS, undefined))
</script>

<template>
  <div class="landing-home-canvas explore">
    <LandingInnerHead
      :title="title"
      :back="{ to: sectionHref('kategori'), label: 'Semua kategori' }"
    >
      <img
        :src="CATEGORY_DRAWINGS[category]"
        alt=""
      />
    </LandingInnerHead>
    <PlayCorner v-if="category === 'play'" />
    <MakeZone
      v-else-if="category === 'make'"
      :is-full="isFull"
      @earn="earn"
    />
    <component
      :is="ZONES[category]"
      v-else
      @earn="earn"
    />
    <CategoryTurn :category="category" />
  </div>
</template>
