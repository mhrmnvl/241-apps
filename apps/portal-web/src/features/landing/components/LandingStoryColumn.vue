<script setup lang="ts">
import { computed } from 'vue'
import type { SchoolProfileEditorial } from '../types'
import { DEFAULT_MEDIA_BASE, resolveMediaUrl } from '../utils/publicLinks'

const props = withDefaults(
  defineProps<{
    editorial: SchoolProfileEditorial
    mediaUrlBase?: string
    mediaUrls?: Record<string, string>
  }>(),
  {
    mediaUrlBase: DEFAULT_MEDIA_BASE,
  },
)

function splitParagraphs(value: string | null | undefined): string[] {
  if (!value) return []
  return value
    .split(/\n+/)
    .map((line) => line.trim())
    .filter(Boolean)
}

const about = computed(() => props.editorial.about)
const missions = computed(() => about.value.missions ?? [])
const highlights = computed(() => props.editorial.highlights ?? [])

const principalPhotoUrl = computed(() =>
  resolveMediaUrl(
    about.value.principalPhotoFileId,
    props.mediaUrlBase,
    props.mediaUrls,
  ),
)

const greetingParagraphs = computed(() =>
  splitParagraphs(about.value.principalGreetingBody),
)
const historyParagraphs = computed(() => splitParagraphs(about.value.history))

const hasVisionOrMissions = computed(
  () => Boolean(about.value.vision?.trim()) || missions.value.length > 0,
)
</script>

<template>
  <div class="profile-right-col">
    <article
      v-if="greetingParagraphs.length > 0"
      class="editorial-block greeting-block"
    >
      <div class="greeting-layout">
        <img
          v-if="principalPhotoUrl"
          :src="principalPhotoUrl"
          alt="Foto Kepala Madrasah MTs Persis 241 Al-Ikhlash"
          width="200"
          height="240"
          loading="lazy"
          class="greeting-photo"
        />
        <div class="greeting-copy">
          <h3 class="editorial-heading">
            {{ about.principalGreetingTitle ?? 'Sambutan Kepala Madrasah' }}
          </h3>
          <p
            v-for="(paragraph, index) in greetingParagraphs"
            :key="index"
            class="editorial-paragraph"
          >
            {{ paragraph }}
          </p>
        </div>
      </div>
    </article>

    <article
      v-if="hasVisionOrMissions"
      class="editorial-block"
    >
      <h3 class="editorial-heading">Visi &amp; Misi</h3>
      <div
        v-if="about.vision"
        class="vision-box"
      >
        <p class="vision-label">Visi</p>
        <p class="vision-text">{{ about.vision }}</p>
      </div>
      <div
        v-if="missions.length > 0"
        class="missions-box"
      >
        <p class="vision-label">Misi</p>
        <ol class="missions-list">
          <li
            v-for="(mission, index) in missions"
            :key="index"
          >
            {{ mission }}
          </li>
        </ol>
      </div>
    </article>

    <article
      v-if="historyParagraphs.length > 0"
      class="editorial-block"
    >
      <h3 class="editorial-heading">Sejarah Madrasah</h3>
      <p
        v-for="(paragraph, index) in historyParagraphs"
        :key="index"
        class="editorial-paragraph"
      >
        {{ paragraph }}
      </p>
    </article>

    <article
      v-if="about.accreditation"
      class="editorial-block accreditation-block"
    >
      <h3 class="editorial-heading">Akreditasi</h3>
      <div class="accreditation-grid">
        <div>
          <p class="accreditation-label">Peringkat</p>
          <p class="accreditation-grade">{{ about.accreditation.grade }}</p>
        </div>
        <div v-if="about.accreditation.certificateNumber">
          <p class="accreditation-label">Nomor Sertifikat</p>
          <p class="accreditation-meta">
            {{ about.accreditation.certificateNumber }}
          </p>
        </div>
        <div v-if="about.accreditation.year">
          <p class="accreditation-label">Tahun Penetapan</p>
          <p class="accreditation-meta">{{ about.accreditation.year }}</p>
        </div>
      </div>
    </article>

    <article
      v-if="highlights.length > 0"
      class="editorial-block"
    >
      <h3 class="editorial-heading">Program Unggulan</h3>
      <ol class="highlights-list">
        <li
          v-for="(item, index) in highlights"
          :key="`${index}-${item.title}`"
          class="highlight-item"
          :class="{ 'highlight-item--featured': index === 0 }"
        >
          <span class="highlight-index">
            {{ String(index + 1).padStart(2, '0') }}
          </span>
          <div>
            <h4 class="highlight-title">{{ item.title }}</h4>
            <p class="highlight-desc">{{ item.description }}</p>
          </div>
        </li>
      </ol>
    </article>
  </div>
</template>
