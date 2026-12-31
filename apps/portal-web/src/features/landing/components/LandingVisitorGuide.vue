<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import { RouterLink } from 'vue-router'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import RowHints from '@/shared/components/RowHints.vue'
import { useLibraryTitlesQuery } from '../composables/useLanding'
import { sectionHref } from '../data/landingSections'
import { VISITOR_GUIDES } from '../data/visitorGuides'

const props = defineProps<{ hasTimetable: boolean }>()

const activeId = ref(VISITOR_GUIDES[0]?.id)
const { data: titles, isPending } = useLibraryTitlesQuery()
const hasLibrary = computed(() => isPending.value || !!titles.value?.length)
const hidden = computed(() =>
  [
    ...(hasLibrary.value ? [] : ['perpustakaan']),
    ...(props.hasTimetable ? [] : ['jadwal', 'besok']),
  ].map(sectionHref),
)
const guides = computed(() =>
  VISITOR_GUIDES.map((guide) => ({
    ...guide,
    links: guide.links.filter(({ to }) => !hidden.value.includes(to)),
  })),
)
</script>

<template>
  <section
    id="pengunjung"
    class="visitor-guide"
    aria-labelledby="visitor-heading"
  >
    <div>
      <h2
        id="visitor-heading"
        class="landing-heading"
      >
        Informasi untuk Anda
      </h2>
      <div class="visitor-tabs sliding-row">
        <Button
          v-for="guide in guides"
          :key="guide.id"
          variant="ghost"
          type="button"
          :aria-pressed="guide.id === activeId"
          @click="activeId = guide.id"
        >
          {{ guide.label }}
        </Button>
        <RowHints />
      </div>
    </div>
    <div class="visitor-groups">
      <article
        v-for="guide in guides"
        :key="guide.id"
        class="visitor-group marker-panel marker-panel--navy"
        :class="{ 'visitor-group--selected': guide.id === activeId }"
      >
        <h3>{{ guide.label }}</h3>
        <ul class="visitor-links">
          <li
            v-for="link in guide.links"
            :key="link.to"
          >
            <RouterLink
              :to="link.to"
              class="visitor-link"
            >
              {{ link.label }}
            </RouterLink>
          </li>
        </ul>
      </article>
    </div>
    <ChoiceArrow
      :choice="activeId"
      from=".visitor-tabs [aria-pressed='true']"
      to=".visitor-group--selected"
    />
  </section>
</template>
