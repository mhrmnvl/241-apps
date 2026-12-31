<script setup lang="ts">
import {
  LandingAchievementsSection,
  LandingClubsSection,
  LandingDaySection,
  LandingPhotosSection,
  LandingStoriesSection,
  LandingWorksSection,
  type PublicSchoolProfile,
} from '@/features/landing'

defineProps<{
  profile: PublicSchoolProfile
  mediaUrls?: Record<string, string>
}>()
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
</template>
