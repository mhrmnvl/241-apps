<script setup lang="ts">
import { useId } from 'vue'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  type AcceptableValue,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import {
  parsePredicateSelect,
  SELECT_NONE,
} from '../composables/useHomeroomStudentDraft'
import type { HomeroomStudentDto, PredicateLetter } from '../types'

defineProps<{
  disabled?: boolean
}>()

const form = defineModel<HomeroomStudentDto>({ required: true })
const id = useId()

const PREDICATES: { value: PredicateLetter; label: string }[] = [
  { value: 'A', label: 'Sangat baik' },
  { value: 'B', label: 'Baik' },
  { value: 'C', label: 'Cukup' },
  { value: 'D', label: 'Perlu bimbingan' },
]

const PERSONALITY = [
  [
    'worshipConduct',
    'Ibadah',
    'Ketaatan menjalankan ibadah, seperti shalat, infak, dan pengajian',
  ],
  [
    'moralConduct',
    'Akhlak',
    'Kesantunan tutur kata, sikap, dan perilaku, termasuk kedisiplinan',
  ],
  [
    'diligence',
    'Kerajinan',
    'Ketekunan belajar, meliputi pengerjaan tugas, keaktifan, dan prestasi',
  ],
] as const

type ConductKey = (typeof PERSONALITY)[number][0]

function updateConduct(field: ConductKey, value: AcceptableValue) {
  form.value[field] = parsePredicateSelect(value)
}
</script>

<template>
  <Card gap="none">
    <CardHeader standard>
      <CardTitle size="md">Kepribadian</CardTitle>
    </CardHeader>
    <CardContent
      variant="standard"
      class="space-y-2"
    >
      <div class="grid gap-x-4 gap-y-2 sm:grid-cols-3">
        <div
          v-for="[field, label, hint] in PERSONALITY"
          :key="field"
          class="space-y-1"
        >
          <FloatingLabelField
            :label="label"
            :for="`${id}-${field}`"
            floating
          >
            <Select
              :disabled="disabled"
              :model-value="form[field] ?? SELECT_NONE"
              @update:model-value="(v) => updateConduct(field, v)"
            >
              <SelectTrigger
                :id="`${id}-${field}`"
                class="w-full"
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem :value="SELECT_NONE">Belum dinilai</SelectItem>
                <SelectItem
                  v-for="p in PREDICATES"
                  :key="p.value"
                  :value="p.value"
                >
                  {{ p.label }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingLabelField>
          <p class="text-xs text-muted-foreground">{{ hint }}</p>
        </div>
      </div>
    </CardContent>
  </Card>
</template>
