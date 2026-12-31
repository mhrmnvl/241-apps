<script setup lang="ts">
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { useServedSections } from '@/features/landing/composables/useServedSections'
import {
  SCHOOL_SECTIONS,
  sectionHref,
} from '@/features/landing/data/landingSections'
import { isSectionFilled } from '@/features/landing/utils/sectionAvailability'
import {
  LandingAchievementsSection,
  LandingClubsSection,
  LandingDaySection,
  LandingPhotosSection,
  LandingStoriesSection,
  LandingWorksSection,
  type PublicSchoolProfile,
} from '@/features/landing'

const props = defineProps<{
  profile: PublicSchoolProfile
  mediaUrls?: Record<string, string>
}>()

const { filledParts, isLanternContentPending, hasLanternContentError } =
  useServedSections()
const isEmpty = computed(
  () =>
    !isLanternContentPending.value &&
    !hasLanternContentError.value &&
    !SCHOOL_SECTIONS.activities.some(({ id }) =>
      isSectionFilled(id, props.profile, filledParts.value),
    ),
)
</script>

<template>
  <LandingDaySection :day-activities="profile.editorial.dayActivities" />
  <LandingPhotosSection
    :slides="profile.editorial.hero.slides"
    :media-urls="mediaUrls"
  />
  <LandingClubsSection
    :extracurriculars="profile.academic?.extracurriculars ?? []"
  />
  <LandingAchievementsSection
    :achievements="profile.academic?.achievements ?? []"
  />
  <LandingStoriesSection :organizations="profile.editorial.organizations" />
  <LandingWorksSection />
  <p
    v-if="isEmpty"
    class="landing-state-shell"
  >
    Belum ada kegiatan yang bisa dibaca.
    <RouterLink :to="sectionHref('kontak')">Hubungi madrasah</RouterLink> untuk
    informasi lebih lanjut.
  </p>
</template>
