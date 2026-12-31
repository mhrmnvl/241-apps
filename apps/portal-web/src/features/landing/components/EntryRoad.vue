<script setup lang="ts">
import { computed } from 'vue'
import { useTodayWib } from '@/shared/composables/useTodayWib'
import bag from '../assets/coretan-bag.svg'
import certificate from '../assets/coretan-certificate.svg'
import book from '../assets/coretan-club-book.svg'
import school from '../assets/coretan-school.svg'
import science from '../assets/coretan-science.svg'
import { entryRoad } from '../utils/entryYear'

const LAST_GRADE = 6
const ENTRY = 1
const DRAWINGS = [bag, school, book, science, certificate]

const props = defineProps<{ grade: number }>()

const today = useTodayWib()
const stops = computed(() => entryRoad(props.grade, today.value))
</script>

<template>
  <ol class="entry-road">
    <li
      v-for="(stop, place) in stops"
      :key="place"
      class="entry-stop"
      :class="{
        'entry-stop--entry': place === ENTRY,
        'entry-stop--later': place === 0 && grade < LAST_GRADE,
      }"
    >
      <img
        :src="DRAWINGS[place]"
        alt=""
        width="56"
        height="56"
      />
      <div :role="place === ENTRY ? 'status' : undefined">
        <strong>{{ stop.year }}</strong>
        <span>{{ stop.text }}</span>
      </div>
    </li>
  </ol>
</template>
