<script setup lang="ts">
import {
  LandingDownloadsSection,
  LandingLettersSection,
  LandingSafetySection,
  LandingSupportSection,
  type PublicSchoolProfile,
} from '@/features/landing'

defineProps<{
  profile: PublicSchoolProfile
  mediaUrls?: Record<string, string>
}>()
</script>

<template>
  <LandingLettersSection
    :letters="profile.editorial.letters"
    :phone="profile.identity?.phone ?? null"
    :email="profile.identity?.email ?? null"
  />
  <LandingSupportSection :support-ways="profile.editorial.supportWays" />
  <LandingDownloadsSection
    :downloads="profile.editorial.downloads ?? []"
    :media-urls="mediaUrls"
  />
  <LandingSafetySection :safety-guides="profile.editorial.safetyGuides" />
</template>
