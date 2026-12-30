<script setup lang="ts">
import { computed } from 'vue'
import type {
  SchoolAcademicSnapshot,
  SchoolIdentitySnapshot,
  SchoolProfileEditorial,
} from '../types'
import { DEFAULT_MEDIA_BASE } from '../utils/publicLinks'
import { unbroken } from '../utils/unbroken'
import LandingIdentityColumn from './LandingIdentityColumn.vue'
import LandingStoryColumn from './LandingStoryColumn.vue'

const props = withDefaults(
  defineProps<{
    editorial: SchoolProfileEditorial
    identity?: SchoolIdentitySnapshot | null
    academic?: SchoolAcademicSnapshot | null
    mediaUrlBase?: string
    mediaUrls?: Record<string, string>
  }>(),
  {
    identity: null,
    academic: null,
    mediaUrlBase: DEFAULT_MEDIA_BASE,
  },
)

const editorialSections = computed(() => {
  const { about, highlights } = props.editorial
  return [
    {
      title: 'Sambutan Kepala Madrasah',
      exists: about.principalGreetingBody?.trim(),
    },
    { title: 'Sejarah Madrasah', exists: about.history?.trim() },
    { title: 'Akreditasi', exists: about.accreditation },
    { title: 'Program Unggulan', exists: highlights?.length },
  ]
})
const pendingEditorial = computed(() =>
  editorialSections.value.filter(({ exists }) => !exists),
)
const hasAnyEditorial = computed(() =>
  editorialSections.value.some(({ exists }) => exists),
)
</script>

<template>
  <section
    id="profil"
    class="profile-section"
    aria-labelledby="profile-section-heading"
  >
    <div class="profile-inner">
      <div class="profile-introduction">
        <h2
          id="profile-section-heading"
          class="landing-heading"
        >
          Mengenal {{ unbroken(identity?.name ?? 'MTs Persis 241 Al-Ikhlash') }}
        </h2>

        <LandingStoryColumn
          v-if="hasAnyEditorial"
          :editorial="editorial"
          :media-url-base="mediaUrlBase"
          :media-urls="mediaUrls"
        />
        <div
          v-for="{ title } in pendingEditorial"
          :key="title"
          class="profile-pending"
        >
          <h3 class="editorial-heading">{{ title }}</h3>
          <p>Belum diisi</p>
        </div>
      </div>
      <div
        class="profile-identity marker-panel marker-panel--white marker-frame"
      >
        <LandingIdentityColumn
          :identity="identity"
          :academic="academic"
          :service-hours="editorial.about.serviceHours ?? null"
        />
      </div>
    </div>
  </section>
</template>
