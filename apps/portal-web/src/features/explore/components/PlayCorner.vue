<script setup lang="ts">
import { computed } from 'vue'
import PartUnavailable from '@/shared/components/PartUnavailable.vue'
import {
  buildGravityPills,
  LandingGravityStage,
  LandingPlaySection,
  usePublicSchoolProfileQuery,
} from '@/features/landing'

const { data: profile, isError, refetch } = usePublicSchoolProfileQuery()
const gravityPills = computed(() =>
  profile.value ? buildGravityPills(profile.value) : [],
)

function retry() {
  void refetch()
}
</script>

<template>
  <LandingPlaySection />
  <div
    v-if="isError && !profile"
    class="gravity-section"
  >
    <PartUnavailable :retry="retry" />
  </div>
  <LandingGravityStage
    v-else
    :pills="gravityPills"
  />
</template>
