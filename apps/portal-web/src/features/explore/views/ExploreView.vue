<script setup lang="ts">
import lantern from '@/features/landing/assets/coretan-lantern.svg'
import { computed } from 'vue'
import {
  buildGravityPills,
  LandingGravityStage,
  LandingPlaySection,
  usePublicSchoolProfileQuery,
} from '@/features/landing'
import LandingInnerHead from '@/features/landing/components/LandingInnerHead.vue'
import ClassZone from '../components/ClassZone.vue'
import DailyZone from '../components/DailyZone.vue'
import LearnZone from '../components/LearnZone.vue'
import MakeZone from '../components/MakeZone.vue'
import PassportCover from '../components/PassportCover.vue'
import PlayZone from '../components/PlayZone.vue'
import ReadZone from '../components/ReadZone.vue'
import { usePassport } from '../composables/usePassport'
import '../styles/explore.css'

const { data: profile } = usePublicSchoolProfileQuery()
const gravityPills = computed(() =>
  profile.value ? buildGravityPills(profile.value) : [],
)

const { earned, isFull, earn, startOver } = usePassport()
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
    <DailyZone @earn="earn" />
    <LearnZone @earn="earn" />
    <PlayZone @earn="earn" />
    <ReadZone @earn="earn" />
    <ClassZone @earn="earn" />
    <MakeZone
      :is-full="isFull"
      @earn="earn"
    />
    <LandingPlaySection />
    <LandingGravityStage :pills="gravityPills" />
  </div>
</template>
