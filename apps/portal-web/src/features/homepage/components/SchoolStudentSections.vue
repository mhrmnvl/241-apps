<script setup lang="ts">
import {
  LandingCurriculumSection,
  LandingLibrarySection,
  LandingMorningSection,
  LandingTimetableSection,
  LandingUniformSection,
  LandingGraduatesSection,
  type PublicSchoolProfile,
  useChosenClass,
} from '@/features/landing'

const props = defineProps<{ profile: PublicSchoolProfile }>()
const emit = defineEmits<{ retry: [] }>()

const { classNames, classroom, choose } = useChosenClass(
  () => props.profile.academic?.timetable ?? [],
)
</script>

<template>
  <template v-if="classroom">
    <LandingTimetableSection
      :classroom="classroom"
      :class-names="classNames"
      @choose="choose"
    />
    <LandingMorningSection :classroom="classroom" />
  </template>
  <LandingUniformSection :uniforms="profile.editorial.uniforms" />
  <LandingCurriculumSection
    :academic="profile.academic ?? null"
    :loading="false"
    :error="false"
    @retry="emit('retry')"
  />
  <LandingLibrarySection />
  <LandingGraduatesSection />
</template>
