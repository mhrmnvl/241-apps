<script setup lang="ts">
import {
  LandingCurriculumSection,
  LandingLibrarySection,
  LandingMorningSection,
  LandingTimetableSection,
  LandingUniformSection,
  LandingWorksSection,
  LandingGraduatesSection,
  type PublicSchoolProfile,
} from '@/features/landing'

defineProps<{ profile: PublicSchoolProfile }>()
const emit = defineEmits<{ retry: [] }>()
</script>

<template>
  <LandingTimetableSection />
  <LandingMorningSection />
  <LandingUniformSection />
  <LandingCurriculumSection
    :academic="profile.academic ?? null"
    :loading="false"
    :error="false"
    @retry="emit('retry')"
  />
  <LandingWorksSection />
  <LandingLibrarySection />
  <LandingGraduatesSection />
</template>
