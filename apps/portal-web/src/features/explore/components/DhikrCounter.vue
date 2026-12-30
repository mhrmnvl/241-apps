<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import ToolCard from '@/shared/components/ToolCard.vue'

const emit = defineEmits<{ done: [] }>()

const EACH = 33
const PHRASES = [
  { arabic: 'سُبْحَانَ اللهِ', latin: 'Subhanallah' },
  { arabic: 'الْحَمْدُ لِلّٰهِ', latin: 'Alhamdulillah' },
  { arabic: 'اللهُ أَكْبَرُ', latin: 'Allahu Akbar' },
]
const TOTAL = EACH * PHRASES.length

const count = ref(0)
const phrase = computed(
  () => PHRASES[Math.min(Math.floor(count.value / EACH), PHRASES.length - 1)],
)
const inPhrase = computed(() =>
  count.value === TOTAL ? EACH : count.value % EACH,
)

function add() {
  if (count.value === TOTAL) return
  count.value += 1
  if (count.value % EACH === 0) navigator.vibrate?.(120)
  if (count.value === TOTAL) emit('done')
}
</script>

<template>
  <ToolCard title="Zikir selepas salat">
    <button
      type="button"
      class="dhikr"
      :aria-label="`Tambah hitungan ${phrase?.latin}`"
      @click="add"
    >
      <span
        class="dhikr-arabic"
        lang="ar"
        dir="rtl"
        >{{ phrase?.arabic }}</span
      >
      <span class="dhikr-count">{{ inPhrase }}</span>
      <span>{{ phrase?.latin }}</span>
    </button>
    <p
      class="tool-note"
      role="status"
    >
      {{
        count === TOTAL
          ? 'Selesai, 33 kali untuk ketiganya.'
          : 'Ketuk lingkarannya. Berganti bacaan tiap 33 kali.'
      }}
    </p>
    <Button
      variant="outline"
      type="button"
      :disabled="count === 0"
      @click="count = 0"
    >
      Ulangi dari nol
    </Button>
  </ToolCard>
</template>
