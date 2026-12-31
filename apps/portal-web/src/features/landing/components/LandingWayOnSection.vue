<script setup lang="ts">
import { formatList } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { useServedSections } from '../composables/useServedSections'
import type { PublicSchoolProfile } from '../types'
import { isSectionFilled } from '../utils/sectionAvailability'

const props = defineProps<{ profile?: PublicSchoolProfile | null }>()
const { filledParts } = useServedSections()

const SIGNPOSTS: { to: string; label: string; parts: [string, string][] }[] = [
  {
    to: '/activities',
    label: 'Kegiatan',
    parts: [
      ['sehari', 'sehari di madrasah'],
      ['foto', 'foto'],
      ['ekskul', 'ekskul'],
      ['prestasi', 'prestasi'],
      ['cerita', 'cerita'],
      ['karya', 'mading'],
    ],
  },
  {
    to: '/admission',
    label: 'Info PPDB',
    parts: [
      ['kenal-mts', 'kenal MTs'],
      ['ppdb', 'cara mendaftar'],
      ['kunjungan', 'kunjungan'],
      ['tanya-jawab', 'tanya jawab'],
    ],
  },
]

const signposts = computed(() =>
  SIGNPOSTS.flatMap(({ to, label, parts }) => {
    const words = formatList(
      parts
        .filter(([id]) => isSectionFilled(id, props.profile, filledParts.value))
        .map(([, word]) => word),
    )
    return words
      ? [{ to, label, text: `${words[0]?.toUpperCase()}${words.slice(1)}.` }]
      : []
  }),
)
</script>

<template>
  <section
    v-if="signposts.length"
    id="lanjut"
    class="way-on-section"
    aria-labelledby="way-on-heading"
  >
    <h2
      id="way-on-heading"
      class="landing-heading"
    >
      Kenali madrasah lebih dekat
    </h2>
    <ul class="signposts">
      <li
        v-for="{ to, label, text } in signposts"
        :key="to"
      >
        <RouterLink
          :to="to"
          class="signpost"
        >
          <span class="signpost-name">{{ label }}</span>
          <span class="signpost-text">{{ text }}</span>
        </RouterLink>
      </li>
    </ul>
  </section>
</template>
