<script setup lang="ts">
import {
  Accordion,
  AccordionContent,
  AccordionItem,
  AccordionTrigger,
} from '@mts241alikhlash/ui/accordion'
import { computed, ref } from 'vue'
import { SAMPLE_ORGANIZATIONS, SAMPLE_STORIES } from '../data/samplePeople'
import AccordionToggleIcon from './AccordionToggleIcon.vue'
import HiddenLantern from './HiddenLantern.vue'
import LandingSectionHead from './LandingSectionHead.vue'

const initials: Record<string, string> = {
  student: 'NS',
  parent: 'NO',
  alumni: 'NA',
}
const activeId = ref('student')
const story = computed(() =>
  SAMPLE_STORIES.find(({ id }) => id === activeId.value),
)
</script>

<template>
  <section
    id="cerita"
    class="stories-section"
    aria-labelledby="stories-heading"
  >
    <LandingSectionHead
      id="stories-heading"
      title="Cerita dari yang menjalaninya"
      is-sample
    />
    <div class="stories-layout">
      <div>
        <div
          class="stories-voices"
          role="group"
          aria-label="Pencerita"
        >
          <button
            v-for="item in SAMPLE_STORIES"
            :key="item.id"
            type="button"
            class="voice"
            :aria-pressed="item.id === activeId"
            @click="activeId = item.id"
          >
            <span
              class="voice-initials"
              aria-hidden="true"
              >{{ initials[item.id] }}</span
            >
            <span class="voice-label">{{ item.voice }}</span>
          </button>
        </div>
        <figure
          v-if="story"
          class="story"
          role="status"
        >
          <blockquote class="story-text">{{ story.text }}</blockquote>
          <figcaption>
            <span class="story-name">{{ story.name }}</span>
            <span>{{ story.detail }}</span>
          </figcaption>
        </figure>
      </div>

      <div>
        <h3 class="stories-subheading">Wadah siswa, orang tua, dan alumni</h3>
        <Accordion type="multiple">
          <AccordionItem
            v-for="organization in SAMPLE_ORGANIZATIONS"
            :key="organization.name"
            :value="organization.name"
          >
            <AccordionTrigger>
              {{ organization.name }}
              <template #icon><AccordionToggleIcon /></template>
            </AccordionTrigger>
            <AccordionContent>{{ organization.text }}</AccordionContent>
          </AccordionItem>
        </Accordion>
      </div>
    </div>
    <HiddenLantern id="stories" />
  </section>
</template>
