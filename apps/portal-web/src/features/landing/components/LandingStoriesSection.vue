<script setup lang="ts">
import {
  Accordion,
  AccordionContent,
  AccordionItem,
  AccordionTrigger,
} from '@mts241alikhlash/ui/accordion'
import { STORY_KEY, STORY_KIND_LABELS, STORY_KINDS } from '@/features/story'
import { landingApi } from '../api/landingApi'
import { useKindPages } from '../composables/useKindPages'
import { SAMPLE_ORGANIZATIONS, SAMPLE_STORIES } from '../data/samplePeople'
import type { SchoolProfileOrganization, StoryKind } from '../types'
import AccordionToggleIcon from './AccordionToggleIcon.vue'
import HiddenLantern from './HiddenLantern.vue'
import LandingSectionHead from './LandingSectionHead.vue'
import LongText from './LongText.vue'
import PaperTurn from './PaperTurn.vue'
import PartUnavailable from '@/shared/components/PartUnavailable.vue'
import SampleNote from './SampleNote.vue'

withDefaults(defineProps<{ organizations?: SchoolProfileOrganization[] }>(), {
  organizations: () => [],
})

const initials: Record<StoryKind, string> = {
  STUDENT: 'NS',
  PARENT: 'NO',
  ALUMNI: 'NA',
}

const {
  shownKinds,
  kind,
  item: story,
  count,
  total,
  paperHeight,
  isSample,
  hasFailed,
  hasPageFailed,
  choose,
  move,
  retry,
  retryPage,
} = useKindPages({
  queryKey: STORY_KEY,
  kinds: STORY_KINDS,
  samples: SAMPLE_STORIES,
  load: landingApi.getStories,
})
</script>

<template>
  <section
    id="cerita"
    class="stories-section"
    aria-labelledby="stories-heading"
  >
    <LandingSectionHead
      id="stories-heading"
      title="Cerita warga madrasah"
      :is-sample="isSample"
    />
    <div class="stories-layout">
      <PartUnavailable
        v-if="hasFailed"
        :retry="retry"
      />
      <div v-else>
        <div
          class="stories-voices"
          role="group"
          aria-label="Pencerita"
        >
          <button
            v-for="item in shownKinds"
            :key="item"
            type="button"
            class="voice"
            :class="`voice--${item.toLowerCase()}`"
            :aria-pressed="item === kind"
            @click="choose(item)"
          >
            <span
              class="voice-initials"
              aria-hidden="true"
              >{{
                isSample ? initials[item] : STORY_KIND_LABELS[item][0]
              }}</span
            >
            <span class="voice-label">{{ STORY_KIND_LABELS[item] }}</span>
          </button>
        </div>
        <figure
          ref="paper"
          class="story turning-paper"
          :style="{ minHeight: paperHeight }"
        >
          <PartUnavailable
            v-if="hasPageFailed"
            :retry="retryPage"
          />
          <div
            v-else
            class="paper-sheet"
            role="status"
          >
            <template v-if="story">
              <span
                v-if="count"
                class="sr-only"
                >{{ count }}</span
              >
              <blockquote class="story-text">
                <LongText
                  :key="story.id"
                  :text="story.body"
                />
              </blockquote>
              <figcaption class="paper-signature">
                <span class="story-name">{{ story.name }}</span>
                <span>{{ story.detail }}</span>
              </figcaption>
            </template>
            <p v-else>Memuat cerita...</p>
          </div>
          <PaperTurn
            noun="Cerita"
            :total="total"
            @move="move"
          />
        </figure>
      </div>

      <div class="stories-groups">
        <h3 class="stories-subheading">Wadah siswa, orang tua, dan alumni</h3>
        <SampleNote v-if="organizations.length === 0" />
        <Accordion type="multiple">
          <AccordionItem
            v-for="(organization, index) in organizations.length
              ? organizations
              : SAMPLE_ORGANIZATIONS"
            :key="index"
            :value="`${index}`"
          >
            <AccordionTrigger>
              {{ organization.name }}
              <template #icon><AccordionToggleIcon /></template>
            </AccordionTrigger>
            <AccordionContent class="organization-text">{{
              organization.text
            }}</AccordionContent>
          </AccordionItem>
        </Accordion>
      </div>
    </div>
    <HiddenLantern id="stories" />
  </section>
</template>
