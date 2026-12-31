<script setup lang="ts">
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { usePublicSchoolProfileQuery } from '@/features/landing'
import type { SchoolPageId } from '@/features/landing/data/landingSections'
import PartUnavailable from '@/shared/components/PartUnavailable.vue'
import SchoolPage from '../components/SchoolPage.vue'

defineProps<{ page: SchoolPageId }>()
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
  <SchoolPage
    :page="page"
    :profile="profile"
    @retry="retry"
  >
    <div
      v-if="isError"
      class="landing-state-shell"
    >
      <PartUnavailable
        subject="Halaman ini"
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
  </SchoolPage>
</template>
