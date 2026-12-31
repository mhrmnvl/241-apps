<script setup lang="ts">
import { inject } from 'vue'
import { REACHABLE_LANTERNS } from '@/features/landing/composables/useReachableLanterns'
import lantern from '@/features/landing/assets/coretan-lantern.svg'
import LandingInnerHead from '@/features/landing/components/LandingInnerHead.vue'
import CategoryChoices from '../components/CategoryChoices.vue'
import PassportCover from '../components/PassportCover.vue'
import { usePassport } from '../composables/usePassport'
import '../styles/explore.css'

const { earned, isFull, startOver } = usePassport(
  inject(REACHABLE_LANTERNS, undefined),
)
</script>

<template>
  <div class="landing-home-canvas explore">
    <LandingInnerHead title="Ruang jelajah">
      <img
        :src="lantern"
        alt=""
      />
    </LandingInnerHead>
    <PassportCover
      :earned="earned"
      :is-full="isFull"
      @start-over="startOver"
    />
    <CategoryChoices />
  </div>
</template>
