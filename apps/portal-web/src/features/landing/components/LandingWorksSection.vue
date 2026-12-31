<script setup lang="ts">
import { WORK_KEY, WORK_KIND_LABELS, WORK_KINDS } from '@/features/work'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import RowHints from '@/shared/components/RowHints.vue'
import { landingApi } from '../api/landingApi'
import calligraphy from '../assets/coretan-calligraphy.svg'
import story from '../assets/coretan-short-story.svg'
import experiment from '../assets/coretan-science-project.svg'
import drawing from '../assets/coretan-drawing.svg'
import review from '../assets/coretan-book-review.svg'
import { useKindPages } from '../composables/useKindPages'
import { SAMPLE_WORKS } from '../data/sampleWorks'
import type { WorkKind } from '../types'
import HiddenLantern from './HiddenLantern.vue'
import LandingSectionHead from './LandingSectionHead.vue'
import LongText from './LongText.vue'
import PartUnavailable from '@/shared/components/PartUnavailable.vue'
import PaperTurn from './PaperTurn.vue'

const drawings: Record<WorkKind, string | null> = {
  POEM: null,
  CALLIGRAPHY: calligraphy,
  SHORT_STORY: story,
  SCIENCE_PROJECT: experiment,
  DRAWING: drawing,
  BOOK_REVIEW: review,
}

const {
  shownKinds,
  kind,
  item: work,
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
  queryKey: WORK_KEY,
  kinds: WORK_KINDS,
  samples: SAMPLE_WORKS,
  load: landingApi.getWorks,
})
</script>

<template>
  <section
    id="karya"
    class="works-section"
    aria-labelledby="works-heading"
  >
    <LandingSectionHead
      id="works-heading"
      title="Mading siswa"
      lead="Ambil satu kertas dari papan untuk membacanya."
      :is-sample="isSample"
    />
    <PartUnavailable
      v-if="hasFailed"
      class="papers-failed"
      :retry="retry"
    />
    <div
      v-else
      class="works-layout"
    >
      <div class="works-board marker-frame">
        <div class="works-notes sliding-row">
          <button
            v-for="item in shownKinds"
            :key="item"
            type="button"
            class="work-note"
            :aria-pressed="item === kind"
            @click="choose(item)"
          >
            <img
              v-if="drawings[item] && item !== kind"
              :src="drawings[item]"
              alt=""
              width="100"
              height="62"
            />
            {{ WORK_KIND_LABELS[item] }}
          </button>
          <RowHints />
        </div>
      </div>
      <div class="works-open">
        <article
          ref="paper"
          class="work-paper turning-paper marker-panel marker-panel--white marker-frame"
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
            <template v-if="work">
              <span
                v-if="count"
                class="sr-only"
                >{{ count }}</span
              >
              <p class="work-kind">{{ WORK_KIND_LABELS[work.kind] }}</p>
              <h3 class="work-title">{{ work.title }}</h3>
              <img
                v-if="work.imageUrl"
                :key="work.imageUrl"
                class="work-picture"
                :src="work.imageUrl"
                :alt="work.imageAltText ?? ''"
              />
              <LongText
                v-if="work.body"
                :key="work.id"
                :text="work.body"
              />
              <p class="work-author paper-signature">
                <span>{{ work.studentName }}, {{ work.className }}</span>
              </p>
            </template>
            <p v-else>Memuat karya...</p>
          </div>
          <PaperTurn
            noun="Karya"
            :total="total"
            @move="move"
          />
        </article>
      </div>
      <HiddenLantern id="works" />
    </div>
    <ChoiceArrow
      :choice="kind"
      from=".work-note[aria-pressed='true']"
      to=".work-paper"
    />
  </section>
</template>
