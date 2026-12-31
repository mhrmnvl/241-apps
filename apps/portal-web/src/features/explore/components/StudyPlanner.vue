<script setup lang="ts">
import { SelectFilter } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { copyText } from '@/shared/utils/copyText'
import { readSavedList, saveList } from '@/shared/utils/savedList'

const emit = defineEmits<{ done: [] }>()

const STORAGE_KEY = 'portal-study-plan'
const DAYS = ['Senin', 'Selasa', 'Rabu', 'Kamis', 'Jumat', 'Sabtu', 'Minggu']
const ACTIVITIES = [
  'Murajaah hafalan',
  'Matematika',
  'IPA',
  'Bahasa Arab',
  'Bahasa Inggris',
  'Membaca buku',
  'Istirahat',
]

const OPTIONS = [
  { value: '', label: 'Belum dipilih' },
  ...ACTIVITIES.map((activity) => ({ value: activity, label: activity })),
]

const plan = ref(readPlan())
const notice = ref('')
const filled = computed(() => plan.value.filter(Boolean).length)

function readPlan(): string[] {
  const saved = readSavedList(STORAGE_KEY).map((entry) => entry.split(':'))
  return DAYS.map((day) => {
    const activity = saved.find(([name]) => name === day)?.[1] ?? ''
    return ACTIVITIES.includes(activity) ? activity : ''
  })
}

function choose(index: number, activity: string) {
  plan.value[index] = activity
  notice.value = ''
  saveList(
    STORAGE_KEY,
    DAYS.map((day, index) => `${day}:${plan.value[index] ?? ''}`),
  )
  if (filled.value >= 3) emit('done')
}

async function copyPlan() {
  const lines = DAYS.map((day, index) => `${day}: ${plan.value[index] || '-'}`)
  notice.value = (await copyText(lines.join('\n')))
    ? 'Jadwal tersalin.'
    : 'Jadwal belum bisa disalin dari browser ini.'
}
</script>

<template>
  <ToolCard title="Jadwal belajar malam">
    <p class="tool-lead">
      Satu kegiatan untuk tiap malam. Tersimpan di perangkat ini saja.
    </p>
    <div class="study-days">
      <SelectFilter
        v-for="(day, index) in DAYS"
        :key="day"
        class="w-full"
        :label="day"
        :options="OPTIONS"
        :model-value="plan[index] ?? ''"
        @update:model-value="choose(index, $event)"
      />
    </div>
    <Button
      type="button"
      :disabled="filled === 0"
      @click="copyPlan"
    >
      Salin jadwal
    </Button>
    <p
      class="tool-note"
      role="status"
    >
      {{ notice }}
    </p>
  </ToolCard>
</template>
