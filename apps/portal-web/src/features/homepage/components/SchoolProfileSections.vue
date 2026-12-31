<script setup lang="ts">
import {
  DEFAULT_MEDIA_BASE,
  LandingFacilitiesSection,
  LandingJourneySection,
  LandingLogoSection,
  LandingPeopleSection,
  LandingProfileSection,
  LandingStructureSection,
  LandingVideoSection,
  LandingVisionSection,
  type PublicSchoolProfile,
} from '@/features/landing'

defineProps<{
  profile: PublicSchoolProfile
  mediaUrls?: Record<string, string>
}>()
</script>

<template>
  <LandingProfileSection
    :editorial="profile.editorial"
    :identity="profile.identity ?? null"
    :academic="profile.academic ?? null"
    :leadership="profile.employee?.leadership ?? []"
    :media-url-base="DEFAULT_MEDIA_BASE"
    :media-urls="mediaUrls"
  />
  <LandingVisionSection :about="profile.editorial.about" />
  <LandingLogoSection />
  <LandingJourneySection :milestones="profile.editorial.milestones" />
  <LandingPeopleSection :leadership="profile.employee?.leadership ?? []" />
  <LandingStructureSection :structure="profile.editorial.structure" />
  <LandingFacilitiesSection :facilities="profile.editorial.facilities" />
  <LandingVideoSection
    v-if="profile.editorial.video"
    :video="profile.editorial.video"
  />
</template>
