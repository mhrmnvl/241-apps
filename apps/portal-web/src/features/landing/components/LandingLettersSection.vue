<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { computed, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import RowHints from '@/shared/components/RowHints.vue'
import { toggled } from '@/shared/utils/toggled'
import { SAMPLE_LETTERS } from '../data/sampleServices'
import type { SchoolProfileLetter } from '../types'
import { questionChannels } from '../utils/questionLinks'
import ChannelButtons from './ChannelButtons.vue'
import LandingSectionHead from './LandingSectionHead.vue'

const props = withDefaults(
  defineProps<{
    letters?: SchoolProfileLetter[]
    phone: string | null
    email: string | null
  }>(),
  { letters: () => [] },
)

const shownLetters = computed(() =>
  props.letters.length ? props.letters : SAMPLE_LETTERS,
)
const chosen = ref(0)
const activeIndex = computed(() =>
  Math.min(chosen.value, shownLetters.value.length - 1),
)
const ready = ref<string[]>([])
const active = computed(() => shownLetters.value[activeIndex.value])
const topic = computed(
  () =>
    `surat ${active.value?.name.toLowerCase().replace(/^surat\s+/, '') ?? ''}`,
)
const missing = computed(() =>
  (active.value?.needs ?? []).filter((need) => !ready.value.includes(need)),
)
const channels = computed(() =>
  questionChannels(props.phone, props.email, {
    name: '',
    topic: topic.value,
    message:
      missing.value.length === 0
        ? 'Semua syaratnya sudah siap. Kapan bisa diurus?'
        : `Yang belum siap: ${missing.value.join('; ')}. Apa yang harus dilakukan?`,
  }),
)

function choose(index: number) {
  chosen.value = index
  ready.value = []
}
</script>

<template>
  <section
    id="surat"
    class="letters-section"
    aria-labelledby="letters-heading"
  >
    <div class="letters-introduction">
      <LandingSectionHead
        id="letters-heading"
        title="Layanan surat"
        lead="Siapkan syaratnya dari rumah, supaya cukup sekali datang."
        :is-sample="letters.length === 0"
      />
      <div class="letters-options sliding-row">
        <Button
          v-for="(letter, index) in shownLetters"
          :key="index"
          variant="outline"
          class="landing-option"
          type="button"
          :aria-pressed="index === activeIndex"
          @click="choose(index)"
        >
          {{ letter.name }}
        </Button>
        <RowHints />
      </div>
    </div>
    <div class="letters-layout">
      <div class="letters-needs marker-panel marker-panel--white marker-frame">
        <div
          class="letters-letterhead"
          aria-hidden="true"
        >
          <img
            src="/logo.webp"
            alt=""
            width="48"
            height="48"
          />
        </div>
        <label
          v-for="need in active?.needs"
          :key="need"
          class="checklist-item"
        >
          <Checkbox
            :model-value="ready.includes(need)"
            @update:model-value="ready = toggled(ready, need)"
          />
          {{ need }}
        </label>
        <p
          class="letters-state marker-note"
          role="status"
        >
          {{
            missing.length === 0
              ? 'Lengkap. Silakan hubungi tata usaha.'
              : `${missing.length} syarat lagi.`
          }}
        </p>
      </div>
      <div
        class="letters-envelope"
        aria-hidden="true"
      />
    </div>
    <ChannelButtons
      v-if="channels.length"
      :channels="channels"
      class="letters-channels"
    />
    <ChoiceArrow
      :choice="activeIndex"
      from=".landing-option[aria-pressed='true']"
      to=".letters-needs"
    />
  </section>
</template>
