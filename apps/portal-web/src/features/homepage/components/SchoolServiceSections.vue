<script setup lang="ts">
import {
  LandingDownloadsSection,
  LandingLettersSection,
  LandingSupportSection,
  type PublicSchoolProfile,
} from '@/features/landing'

defineProps<{ profile: PublicSchoolProfile }>()
</script>

<template>
  <LandingLettersSection
    :phone="profile.identity?.phone ?? null"
    :email="profile.identity?.email ?? null"
  />
  <LandingSupportSection />
  <LandingDownloadsSection />
</template>
