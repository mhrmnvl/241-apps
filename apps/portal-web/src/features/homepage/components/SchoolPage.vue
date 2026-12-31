<script setup lang="ts">
import school from '@/features/landing/assets/coretan-school.svg'
import bag from '@/features/landing/assets/coretan-bag.svg'
import ball from '@/features/landing/assets/coretan-club-ball.svg'
import form from '@/features/landing/assets/coretan-certificate.svg'
import letter from '@/features/landing/assets/coretan-letter.svg'
import { computed } from 'vue'
import type { PublicSchoolProfile } from '@/features/landing'
import LandingInnerHead from '@/features/landing/components/LandingInnerHead.vue'
import {
  SCHOOL_PAGES,
  type SchoolPageId,
} from '@/features/landing/data/landingSections'
import SchoolActivitySections from './SchoolActivitySections.vue'
import SchoolAdmissionSections from './SchoolAdmissionSections.vue'
import SchoolProfileSections from './SchoolProfileSections.vue'
import SchoolServiceSections from './SchoolServiceSections.vue'
import SchoolStudentSections from './SchoolStudentSections.vue'

const props = defineProps<{
  page: SchoolPageId
  profile: PublicSchoolProfile | undefined
  mediaUrls?: Record<string, string>
}>()
const emit = defineEmits<{ retry: [] }>()

const DRAWINGS = {
  about: school,
  students: bag,
  activities: ball,
  services: letter,
  admission: form,
}
const SMALL_DRAWINGS: SchoolPageId[] = ['students', 'activities']
const title = computed(
  () => SCHOOL_PAGES.find(({ id }) => id === props.page)?.label ?? '',
)
</script>

<template>
  <div class="landing-home-canvas">
    <LandingInnerHead :title="title">
      <img
        :src="DRAWINGS[page]"
        :class="{ 'inner-drawing-wide': !SMALL_DRAWINGS.includes(page) }"
        alt=""
      />
    </LandingInnerHead>
    <slot v-if="!profile" />
    <SchoolProfileSections
      v-else-if="page === 'about'"
      :profile="profile"
      :media-urls="mediaUrls"
    />
    <SchoolStudentSections
      v-else-if="page === 'students'"
      :profile="profile"
      @retry="emit('retry')"
    />
    <SchoolActivitySections
      v-else-if="page === 'activities'"
      :profile="profile"
      :media-urls="mediaUrls"
    />
    <SchoolAdmissionSections
      v-else-if="page === 'admission'"
      :profile="profile"
    />
    <SchoolServiceSections
      v-else
      :profile="profile"
      :media-urls="mediaUrls"
    />
  </div>
</template>
