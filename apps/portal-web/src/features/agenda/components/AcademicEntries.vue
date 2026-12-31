<script setup lang="ts">
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { usePublicSchoolProfileQuery } from '@/features/landing/composables/useLanding'
import { entryDates } from '@/features/landing/utils/academicEntry'

const STEP = 12

const props = defineProps<{ scope: 'upcoming' | 'past' }>()

const { data: profile } = usePublicSchoolProfileQuery()
const shownCount = ref(STEP)
const entries = computed(() => {
  const today = todayWib()
  const all = profile.value?.academic?.calendar ?? []
  return props.scope === 'upcoming'
    ? all.filter(({ endDate }) => endDate >= today)
    : all.filter(({ endDate }) => endDate < today).reverse()
})
</script>

<template>
  <section
    v-if="entries.length"
    class="academic-entries space-y-4"
    aria-labelledby="academic-entries-heading"
  >
    <h2
      id="academic-entries-heading"
      class="landing-heading"
    >
      Kalender akademik
    </h2>
    <ul class="grid gap-x-6 gap-y-4 sm:grid-cols-2 lg:grid-cols-3">
      <li
        v-for="(entry, place) in entries.slice(0, shownCount)"
        :key="place"
        class="min-w-0 space-y-1 wrap-anywhere"
      >
        <Badge class="max-w-full shrink whitespace-normal">{{
          entry.typeName
        }}</Badge>
        <h3 class="card-heading">{{ entry.title }}</h3>
        <p class="text-sm text-muted-foreground">{{ entryDates(entry) }}</p>
      </li>
    </ul>
    <Button
      v-if="entries.length > shownCount"
      type="button"
      variant="outline"
      @click="shownCount += STEP"
    >
      Tampilkan lebih banyak
    </Button>
  </section>
</template>
