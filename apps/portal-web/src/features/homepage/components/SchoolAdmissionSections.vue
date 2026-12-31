<script setup lang="ts">
import {
  LandingAdmissionSection,
  LandingCtaSection,
  LandingFaqSection,
  LandingSchoolTypeSection,
  LandingVisitSection,
  type PublicSchoolProfile,
} from '@/features/landing'

defineProps<{ profile: PublicSchoolProfile }>()
</script>

<template>
  <LandingSchoolTypeSection />
  <LandingAdmissionSection />
  <LandingVisitSection
    :visit="profile.editorial.visit"
    :phone="profile.identity?.phone ?? null"
    :email="profile.identity?.email ?? null"
  />
  <LandingFaqSection
    :identity="profile.identity ?? null"
    :service-hours="profile.editorial.about.serviceHours ?? null"
    :curriculum-name="profile.academic?.primaryCurriculumName ?? null"
  />
  <LandingCtaSection
    :cta-label="profile.editorial.hero.primaryCtaLabel"
    :cta-url="profile.editorial.hero.primaryCtaUrl"
  />
</template>
