<script setup lang="ts">
import school from '@/features/landing/assets/coretan-school.svg'
import bag from '@/features/landing/assets/coretan-bag.svg'
import letter from '@/features/landing/assets/coretan-letter.svg'
import { ServiceUnavailable } from '@mts241alikhlash/ui'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { computed } from 'vue'
import {
  DEFAULT_MEDIA_BASE,
  usePublicSchoolProfileQuery,
} from '@/features/landing'
import LandingInnerHead from '@/features/landing/components/LandingInnerHead.vue'
import SchoolStudentSections from '../components/SchoolStudentSections.vue'
import SchoolProfileSections from '../components/SchoolProfileSections.vue'
import SchoolServiceSections from '../components/SchoolServiceSections.vue'

const props = defineProps<{ page: 'about' | 'students' | 'services' }>()
const pages = {
  about: { title: 'Profil', icon: school },
  students: { title: 'Siswa', icon: bag },
  services: { title: 'Layanan', icon: letter },
}
const current = computed(() => pages[props.page])
const {
  data: profile,
  isError,
  isPending,
  refetch,
} = usePublicSchoolProfileQuery()

function retry() {
  void refetch()
}
</script>

<template>
  <div class="landing-home-canvas">
    <LandingInnerHead :title="current.title">
      <img
        :src="current.icon"
        :class="{ 'inner-drawing-wide': page !== 'students' }"
        alt=""
      />
    </LandingInnerHead>
    <template v-if="profile">
      <SchoolProfileSections
        v-if="page === 'about'"
        :profile="profile"
        :media-url-base="DEFAULT_MEDIA_BASE"
      />
      <SchoolStudentSections
        v-else-if="page === 'students'"
        :profile="profile"
        @retry="retry"
      />
      <SchoolServiceSections
        v-else
        :profile="profile"
      />
    </template>
    <div
      v-else-if="isError"
      class="landing-state-shell"
    >
      <ServiceUnavailable
        subject="Profil madrasah"
        message="Periksa koneksi internet, lalu coba lagi."
        :retry="retry"
      />
    </div>
    <div
      v-else-if="isPending"
      class="landing-state-shell"
      role="status"
    >
      <p class="landing-state-title">
        Memuat profil MTs Persis 241 Al-Ikhlash...
      </p>
      <Skeleton class="mt-4 h-4 w-full max-w-xl bg-card" />
    </div>
    <p
      v-else
      class="landing-state-shell"
    >
      Profil madrasah belum tersedia.
    </p>
  </div>
</template>
