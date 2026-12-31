<script setup lang="ts">
import type {
  SchoolAcademicSnapshot,
  SchoolIdentitySnapshot,
  SchoolProfileEditorial,
} from '../types'
import { DEFAULT_MEDIA_BASE } from '../utils/publicLinks'
import { unbroken } from '../utils/unbroken'
import LandingIdentityColumn from './LandingIdentityColumn.vue'
import LandingStoryColumn from './LandingStoryColumn.vue'

withDefaults(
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
          :editorial="editorial"
          :media-url-base="mediaUrlBase"
          :media-urls="mediaUrls"
        />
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
