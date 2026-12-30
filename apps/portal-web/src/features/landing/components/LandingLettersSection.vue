<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { computed, ref } from 'vue'
import { toggled } from '@/shared/utils/toggled'
import { SAMPLE_LETTERS } from '../data/sampleServices'
import { questionChannels } from '../utils/questionLinks'
import ChannelButtons from './ChannelButtons.vue'
import LandingSectionHead from './LandingSectionHead.vue'

const props = defineProps<{ phone: string | null; email: string | null }>()

const activeId = ref('active')
const ready = ref<string[]>([])
const active = computed(() =>
  SAMPLE_LETTERS.find(({ id }) => id === activeId.value),
)
const missing = computed(() =>
  (active.value?.needs ?? []).filter((need) => !ready.value.includes(need)),
)
const channels = computed(() =>
  questionChannels(props.phone, props.email, {
    name: '',
    topic: `surat ${active.value?.name.toLowerCase()}`,
    message:
      missing.value.length === 0
        ? 'Semua syaratnya sudah siap. Kapan bisa diurus?'
        : `Yang belum siap: ${missing.value.join('; ')}. Apa yang harus dilakukan?`,
  }),
)

function choose(id: string) {
  activeId.value = id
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
        title="Mau mengurus surat apa?"
        lead="Siapkan syaratnya dari rumah, supaya cukup sekali datang."
        is-sample
      />
      <div class="letters-options">
        <Button
          v-for="letter in SAMPLE_LETTERS"
          :key="letter.id"
          variant="outline"
          class="landing-option"
          type="button"
          :aria-pressed="letter.id === activeId"
          @click="choose(letter.id)"
        >
          {{ letter.name }}
        </Button>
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
              ? 'Lengkap. Tinggal hubungi tata usaha.'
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
  </section>
</template>
