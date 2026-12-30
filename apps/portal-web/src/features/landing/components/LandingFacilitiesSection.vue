<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import mosque from '../assets/coretan-campus-mosque.svg'
import classrooms from '../assets/coretan-campus-classrooms.svg'
import laboratory from '../assets/coretan-campus-laboratory.svg'
import clinic from '../assets/coretan-campus-clinic.svg'
import library from '../assets/coretan-campus-library.svg'
import office from '../assets/coretan-campus-office.svg'
import field from '../assets/coretan-campus-field.svg'
import canteen from '../assets/coretan-campus-canteen.svg'
import { SAMPLE_FACILITIES } from '../data/sampleActivities'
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
const activeId = ref('mosque')
const mapPlaces = Object.entries(drawings).flatMap(([id, picture]) => {
  const place = SAMPLE_FACILITIES.find((item) => item.id === id)
  return place ? [{ ...place, picture }] : []
})
const active = computed(() =>
  SAMPLE_FACILITIES.find(({ id }) => id === activeId.value),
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
      title="Jalan-jalan keliling madrasah"
      lead="Pilih tempat di peta untuk melihat gunanya. Letak bangunan di gambar belum sesuai aslinya."
      is-sample
    />
    <div class="campus">
      <div class="campus-map marker-panel marker-panel--paper marker-frame">
        <span
          class="campus-road"
          aria-hidden="true"
        />
        <button
          v-for="facility in mapPlaces"
          :key="facility.id"
          type="button"
          class="campus-pin"
          :aria-label="facility.name"
          :aria-pressed="facility.id === activeId"
          @click="activeId = facility.id"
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
          <h3 class="campus-name">{{ active.name }}</h3>
          <p>{{ active.text }}</p>
        </div>
        <details class="campus-directory">
          <summary>Daftar tempat</summary>
          <ol class="campus-list">
            <li
              v-for="(facility, index) in SAMPLE_FACILITIES"
              :key="facility.id"
            >
              <Button
                type="button"
                class="landing-option w-full"
                :variant="facility.id === activeId ? 'default' : 'outline'"
                :aria-pressed="facility.id === activeId"
                @click="activeId = facility.id"
              >
                {{ index + 1 }}. {{ facility.name }}
              </Button>
            </li>
          </ol>
        </details>
      </div>
    </div>
  </section>
</template>
