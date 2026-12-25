<script setup lang="ts">
import { computed } from 'vue'
import type {
  SchoolAcademicSnapshot,
  SchoolEmployeeSnapshot,
  SchoolIdentitySnapshot,
  SchoolProfileEditorial,
} from '../types'
import { DEFAULT_MEDIA_BASE } from '../utils/publicLinks'
import LandingIdentityColumn from './LandingIdentityColumn.vue'
import LandingStoryColumn from './LandingStoryColumn.vue'

const props = withDefaults(
  defineProps<{
    editorial: SchoolProfileEditorial
    identity?: SchoolIdentitySnapshot | null
    academic?: SchoolAcademicSnapshot | null
    employee?: SchoolEmployeeSnapshot | null
    mediaUrlBase?: string
    mediaUrls?: Record<string, string>
  }>(),
  {
    identity: null,
    academic: null,
    employee: null,
    mediaUrlBase: DEFAULT_MEDIA_BASE,
  },
)

const hasAnyEditorial = computed(() => {
  const about = props.editorial.about
  const missions = about.missions ?? []
  const highlights = props.editorial.highlights ?? []
  return (
    Boolean(about.principalGreetingBody?.trim()) ||
    Boolean(about.vision?.trim()) ||
    missions.length > 0 ||
    Boolean(about.history?.trim()) ||
    Boolean(about.accreditation) ||
    highlights.length > 0
  )
})
</script>

<template>
  <section
    id="profil"
    class="profile-section"
    aria-labelledby="profile-section-heading"
  >
    <div class="profile-inner">
      <div class="profile-header">
        <p class="profile-kicker">Identitas &amp; Profil Resmi</p>
        <h2
          id="profile-section-heading"
          class="profile-heading"
        >
          Mengenal {{ identity?.name ?? 'MTs Persis 241 Al-Ikhlash' }}
        </h2>
      </div>

      <div
        class="profile-grid"
        :class="{ 'profile-grid--split': hasAnyEditorial }"
      >
        <LandingIdentityColumn
          :identity="identity"
          :academic="academic"
          :employee="employee"
          :service-hours="editorial.about.serviceHours ?? null"
        />

        <LandingStoryColumn
          v-if="hasAnyEditorial"
          :editorial="editorial"
          :media-url-base="mediaUrlBase"
          :media-urls="mediaUrls"
        />
      </div>
    </div>
  </section>
</template>
