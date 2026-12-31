<script setup lang="ts">
import guestClass from '../assets/coretan-guest-class.svg'
import bookDonation from '../assets/coretan-book-donation.svg'
import partnership from '../assets/coretan-partnership.svg'
import alms from '../assets/coretan-alms.svg'
import { Button } from '@mts241alikhlash/ui/button'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import { sectionHref } from '../data/landingSections'
import { SUPPORT_WAYS } from '../data/schoolGuides'
import type { SchoolProfileTitledText } from '../types'
import LandingSectionHead from './LandingSectionHead.vue'

const props = withDefaults(
  defineProps<{ supportWays?: SchoolProfileTitledText[] }>(),
  { supportWays: () => [] },
)

const COUNTS = ['Satu', 'Dua', 'Tiga', 'Empat']
const ways = computed(() =>
  props.supportWays.length ? props.supportWays : SUPPORT_WAYS,
)
const drawings = [guestClass, bookDonation, partnership, alms]
</script>

<template>
  <section
    id="dukung"
    class="support-section"
    aria-labelledby="support-heading"
  >
    <LandingSectionHead
      id="support-heading"
      title="Dukung madrasah"
      :lead="`${COUNTS[ways.length - 1]} cara yang bisa dimulai dari satu pesan.`"
    />
    <div class="support-layout">
      <ul class="support-ways">
        <li
          v-for="(way, index) in ways"
          :key="index"
          class="support-way"
        >
          <img
            class="support-icon"
            :src="drawings[index]"
            alt=""
            width="84"
            height="80"
          />
          <h3 class="support-title">{{ way.title }}</h3>
          <p>{{ way.text }}</p>
        </li>
      </ul>
      <div class="support-message">
        <Button as-child>
          <RouterLink :to="sectionHref('tanya-jawab')">Tulis pesan</RouterLink>
        </Button>
      </div>
    </div>
  </section>
</template>
