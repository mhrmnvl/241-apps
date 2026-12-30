<script setup lang="ts">
import {
  LandingJourneySection,
  LandingPeopleSection,
  LandingProfileSection,
  LandingStructureSection,
  LandingVisionSection,
  type PublicSchoolProfile,
} from '@/features/landing'

defineProps<{
  profile: PublicSchoolProfile
  mediaUrlBase: string
  mediaUrls?: Record<string, string>
}>()
</script>

<template>
  <LandingProfileSection
    :editorial="profile.editorial"
    :identity="profile.identity ?? null"
    :academic="profile.academic ?? null"
    :media-url-base="mediaUrlBase"
    :media-urls="mediaUrls"
  />
  <LandingVisionSection :about="profile.editorial.about" />
  <LandingJourneySection />
  <LandingPeopleSection :leadership="profile.employee?.leadership ?? []" />
  <LandingStructureSection />
</template>
