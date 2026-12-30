<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import { toggled } from '@/shared/utils/toggled'
import ball from '../assets/coretan-club-ball.svg'
import book from '../assets/coretan-club-book.svg'
import camera from '../assets/coretan-club-camera.svg'
import drum from '../assets/coretan-club-drum.svg'
import flag from '../assets/coretan-club-flag.svg'
import pen from '../assets/coretan-club-pen.svg'
import robot from '../assets/coretan-club-robot.svg'
import star from '../assets/coretan-club-star.svg'
import target from '../assets/coretan-club-target.svg'
import voice from '../assets/coretan-club-voice.svg'
import { SAMPLE_CLUBS, type Club } from '../data/sampleActivities'
import type { SchoolAcademicExtracurricular } from '../types'
import { CLUB_INTERESTS, clubInterests, matchClubs } from '../utils/clubMatch'
import { clubPicture } from '../utils/clubPicture'
import LandingSectionHead from './LandingSectionHead.vue'

const props = defineProps<{
  extracurriculars: SchoolAcademicExtracurricular[]
}>()

const drawings = {
  ball,
  book,
  camera,
  drum,
  flag,
  pen,
  robot,
  star,
  target,
  voice,
}
const picked = ref<string[]>([])

const clubs = computed<Club[]>(() =>
  props.extracurriculars.length
    ? props.extracurriculars.map(({ id, name, description }) => ({
        id,
        name,
        description: description ?? '',
      }))
    : SAMPLE_CLUBS,
)
const matches = computed(() => matchClubs(clubs.value, picked.value))
</script>

<template>
  <section
    id="ekskul"
    class="clubs-section"
    aria-labelledby="clubs-heading"
  >
    <div class="clubs-filters">
      <LandingSectionHead
        id="clubs-heading"
        title="Cari ekskul yang cocok"
        lead="Pilih yang kamu suka, boleh lebih dari satu."
        :is-sample="extracurriculars.length === 0"
      />
      <div
        class="explorer-tabs clubs-choices"
        role="group"
        aria-label="Yang kamu suka"
      >
        <Button
          v-for="interest in CLUB_INTERESTS"
          :key="interest"
          class="marker-chip"
          :variant="picked.includes(interest) ? 'default' : 'outline'"
          type="button"
          :aria-pressed="picked.includes(interest)"
          @click="picked = toggled(picked, interest)"
        >
          {{ interest }}
        </Button>
      </div>
      <p
        class="clubs-count"
        role="status"
      >
        <template v-if="picked.length === 0">
          Ada {{ clubs.length }} pilihan ekskul.
        </template>
        <template v-else-if="matches.length > 0">
          {{ matches.length }} ekskul cocok untukmu.
        </template>
        <template v-else>
          Belum ada ekskul untuk pilihan itu. Coba tambah pilihan lain.
        </template>
      </p>
    </div>
    <TransitionGroup
      name="club"
      tag="ul"
      class="clubs-list"
    >
      <li
        v-for="club in matches"
        :key="club.id"
        class="club marker-panel marker-panel--white"
      >
        <img
          :src="drawings[clubPicture(club)]"
          alt=""
          width="74"
          height="69"
          loading="lazy"
        />
        <div>
          <h3 class="club-name">{{ club.name }}</h3>
          <p class="club-text">{{ club.description }}</p>
          <p
            v-if="clubInterests(club).length"
            class="club-interests"
          >
            {{ clubInterests(club).join(', ') }}
          </p>
        </div>
      </li>
    </TransitionGroup>
  </section>
</template>
