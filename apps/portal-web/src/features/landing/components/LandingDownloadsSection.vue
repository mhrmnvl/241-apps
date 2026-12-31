<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { formatBytes } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { usePublicAdmissionQuery } from '../composables/useLanding'
import type { SchoolProfileDownload } from '../types'
import { ADMISSION_URL, resolveMediaUrl } from '../utils/publicLinks'
import LandingSectionHead from './LandingSectionHead.vue'

const MANY = 4

const props = defineProps<{
  downloads: SchoolProfileDownload[]
  mediaUrls?: Record<string, string>
}>()

const { data: admission } = usePublicAdmissionQuery()
const files = computed(() => [
  ...props.downloads.map(({ title, description, fileId }) => ({
    title,
    description,
    href: resolveMediaUrl(fileId, undefined, props.mediaUrls),
    action: 'Buka PDF',
    label: `Buka ${title} (PDF)`,
  })),
  ...(admission.value?.downloads ?? []).map((file) => ({
    title: file.title,
    description: file.description,
    href: `${ADMISSION_URL}/admissions/downloads/${file.id}/file`,
    action: 'Unduh PDF',
    label: `Unduh PDF: ${file.title}, ${formatBytes(file.sizeBytes)}`,
  })),
])
</script>

<template>
  <section
    id="unduhan"
    class="downloads-section"
    :class="{
      'downloads-section--brochure': files.length === 0,
      'downloads-section--many': files.length > MANY,
    }"
    aria-labelledby="downloads-heading"
  >
    <div class="brochure-introduction">
      <LandingSectionHead
        id="downloads-heading"
        title="Unduhan"
      />
      <div class="brochure-summary">
        <h3 class="download-name">Brosur madrasah</h3>
        <p class="download-text">
          Satu lembar profil, selalu memakai data terbaru.
        </p>
        <Button
          variant="link"
          as-child
          ><RouterLink to="/brochure"> Buka dan cetak </RouterLink></Button
        >
      </div>
    </div>
    <div
      class="brochure-drawing"
      aria-hidden="true"
    >
      <img
        src="/logo.webp"
        alt=""
        width="76"
        height="76"
      />
    </div>
    <ul
      v-if="files.length > 0"
      class="downloads"
    >
      <li
        v-for="(file, place) in files"
        :key="place"
        class="download"
      >
        <h3 class="download-name">{{ file.title }}</h3>
        <p
          v-if="file.description"
          class="download-text"
        >
          {{ file.description }}
        </p>
        <Button
          v-if="file.href"
          as="a"
          variant="link"
          :href="file.href"
          target="_blank"
          rel="noopener noreferrer"
          :aria-label="file.label"
        >
          {{ file.action }}
        </Button>
      </li>
    </ul>
  </section>
</template>
