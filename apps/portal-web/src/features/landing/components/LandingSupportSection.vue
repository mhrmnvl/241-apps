<script setup lang="ts">
import guestClass from '../assets/coretan-guest-class.svg'
import bookDonation from '../assets/coretan-book-donation.svg'
import partnership from '../assets/coretan-partnership.svg'
import alms from '../assets/coretan-alms.svg'
import { Button } from '@mts241alikhlash/ui/button'
import { SUPPORT_WAYS } from '../data/schoolGuides'
import LandingSectionHead from './LandingSectionHead.vue'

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
      title="Ikut membesarkan madrasah"
      lead="Empat cara yang bisa dimulai dari satu pesan."
    />
    <div class="support-layout">
      <ul class="support-ways">
        <li
          v-for="(way, index) in SUPPORT_WAYS"
          :key="way.title"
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
        <Button
          as="a"
          href="/#tanya-jawab"
        >
          Tulis pesan
        </Button>
      </div>
    </div>
  </section>
</template>
