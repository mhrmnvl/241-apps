<script setup lang="ts">
import { computed, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import mosque from '../assets/coretan-campus-mosque.svg'
import classrooms from '../assets/coretan-campus-classrooms.svg'
import laboratory from '../assets/coretan-campus-laboratory.svg'
import clinic from '../assets/coretan-campus-clinic.svg'
import library from '../assets/coretan-campus-library.svg'
import office from '../assets/coretan-campus-office.svg'
import field from '../assets/coretan-campus-field.svg'
import canteen from '../assets/coretan-campus-canteen.svg'
import { SAMPLE_FACILITIES } from '../data/sampleActivities'
import type { SchoolProfileFacility } from '../types'
import LandingSectionHead from './LandingSectionHead.vue'

const drawings = {
  mosque,
  classrooms,
  laboratory,
  clinic,
  library,
  office,
  field,
  canteen,
}
const props = withDefaults(
  defineProps<{ facilities?: SchoolProfileFacility[] }>(),
  { facilities: () => [] },
)

const places = computed(() => {
  const filled = props.facilities.length
    ? props.facilities.map(({ building, name, text }) => ({
        id: building.toLowerCase(),
        name,
        text,
      }))
    : SAMPLE_FACILITIES
  return Object.entries(drawings).flatMap(([id, picture]) =>
    filled
      .filter((place) => place.id === id)
      .map((place) => ({ ...place, picture })),
  )
})
const chosenId = ref('')
const active = computed(
  () => places.value.find(({ id }) => id === chosenId.value) ?? places.value[0],
)
</script>

<template>
  <section
    id="fasilitas"
    class="facilities-section"
    aria-labelledby="facilities-heading"
  >
    <LandingSectionHead
      id="facilities-heading"
      title="Fasilitas madrasah"
      lead="Pilih tempat di peta untuk melihat gunanya. Letak bangunan di gambar belum sesuai aslinya."
      :is-sample="facilities.length === 0"
    />
    <div class="campus">
      <div
        class="campus-map marker-panel marker-panel--paper marker-frame"
        :style="{ '--places': Math.min(places.length, 4) }"
      >
        <span
          class="campus-road"
          aria-hidden="true"
        />
        <button
          v-for="facility in places"
          :key="facility.id"
          type="button"
          class="campus-pin"
          :aria-label="facility.name"
          :aria-pressed="facility.id === active?.id"
          @click="chosenId = facility.id"
        >
          <img
            :src="facility.picture"
            alt=""
            width="160"
            height="104"
            loading="lazy"
          />
          <span>{{ facility.name }}</span>
        </button>
      </div>
      <div class="campus-side">
        <div
          v-if="active"
          class="campus-detail"
          role="status"
        >
          <h3 class="campus-name arrow-room">{{ active.name }}</h3>
          <p>{{ active.text }}</p>
        </div>
      </div>
    </div>
    <ChoiceArrow
      :choice="active?.id"
      from=".campus-pin[aria-pressed='true']"
      to=".campus-detail .campus-name"
    />
  </section>
</template>
