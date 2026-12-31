<script setup lang="ts">
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { useLibraryTitlesQuery } from '@/features/landing/composables/useLanding'
import {
  SCHOOL_SECTIONS,
  sectionHref,
} from '@/features/landing/data/landingSections'
import { isSectionFilled } from '@/features/landing/utils/sectionAvailability'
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
const library = useLibraryTitlesQuery()
const isEmpty = computed(
  () =>
    !library.isPending.value &&
    !library.isError.value &&
    !SCHOOL_SECTIONS.students.some(({ id }) =>
      isSectionFilled(
        id,
        props.profile,
        library.data.value?.length ? ['perpustakaan'] : [],
      ),
    ),
)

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
  <LandingGraduatesSection :graduates="profile.editorial.graduates ?? []" />
  <p
    v-if="isEmpty"
    class="landing-state-shell"
  >
    Belum ada informasi untuk siswa.
    <RouterLink :to="sectionHref('kontak')">Hubungi madrasah</RouterLink> untuk
    informasi lebih lanjut.
  </p>
</template>
