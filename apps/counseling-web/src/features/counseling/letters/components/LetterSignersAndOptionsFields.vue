<script setup lang="ts">
import { computed } from 'vue'
import type { LetterSigner } from '@/features/counseling/letter-settings/types'
import type { SemesterRef } from '@/features/counseling/references/types'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { ActivityItem } from '../types'
import LetterPrintOptionsBox from './LetterPrintOptionsBox.vue'

const props = defineProps<{
  semesters: readonly SemesterRef[]
  signers: readonly LetterSigner[]
  activities: readonly ActivityItem[]
  canReadActivities: boolean
  disabled?: boolean
}>()

const showSemesters = computed(() => props.semesters.length > 0)
const showActivities = computed(
  () => props.canReadActivities && props.activities.length > 0,
)

function onNullableSelect(
  next: AcceptableValue,
  handleChange: (val: string) => void,
) {
  if (typeof next !== 'string') return
  handleChange(next === 'NONE' ? '' : next)
}
</script>

<template>
  <div class="space-y-4">
    <div class="grid gap-4 sm:grid-cols-2">
      <FloatingField
        v-slot="{ value, handleChange }"
        name="primarySignerId"
        label="Penandatangan Utama"
        always-float
      >
        <Select
          :model-value="typeof value === 'string' && value ? value : 'NONE'"
          :disabled="disabled"
          @update:model-value="onNullableSelect($event, handleChange)"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Otomatis dari default" />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem value="NONE">
              Gunakan Default Kepala Madrasah
            </SelectItem>
            <SelectItem
              v-for="s in signers"
              :key="s.id"
              :value="s.id"
            >
              {{ s.name }} · {{ s.title }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingField>

      <FloatingField
        v-slot="{ value, handleChange }"
        name="secondarySignerId"
        label="Penandatangan Kedua (Mengetahui)"
        always-float
      >
        <Select
          :model-value="typeof value === 'string' && value ? value : 'NONE'"
          :disabled="disabled"
          @update:model-value="onNullableSelect($event, handleChange)"
        >
          <FormControl>
            <SelectTrigger class="w-full">
              <SelectValue placeholder="Tanpa penandatangan kedua" />
            </SelectTrigger>
          </FormControl>
          <SelectContent>
            <SelectItem value="NONE">
              Tidak ada / Default jenis surat
            </SelectItem>
            <SelectItem
              v-for="s in signers"
              :key="s.id"
              :value="s.id"
            >
              {{ s.name }} · {{ s.title }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingField>

      <div
        v-if="showSemesters"
        :class="!showActivities ? 'sm:col-span-2' : undefined"
      >
        <FloatingField
          v-slot="{ value, handleChange }"
          name="semesterId"
          label="Semester"
          always-float
        >
          <Select
            :model-value="typeof value === 'string' && value ? value : 'NONE'"
            :disabled="disabled"
            @update:model-value="onNullableSelect($event, handleChange)"
          >
            <FormControl>
              <SelectTrigger class="w-full">
                <SelectValue placeholder="Otomatis semester aktif" />
              </SelectTrigger>
            </FormControl>
            <SelectContent>
              <SelectItem value="NONE">Otomatis Semester Aktif</SelectItem>
              <SelectItem
                v-for="sem in semesters"
                :key="sem.id"
                :value="sem.id"
              >
                {{ sem.name
                }}{{ sem.academicYearName ? ` · ${sem.academicYearName}` : '' }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingField>
      </div>

      <div
        v-if="showActivities"
        :class="!showSemesters ? 'sm:col-span-2' : undefined"
      >
        <FloatingField
          v-slot="{ value, handleChange }"
          name="activityId"
          label="Tautkan Kegiatan Kesantrian"
          always-float
        >
          <Select
            :model-value="typeof value === 'string' && value ? value : 'NONE'"
            :disabled="disabled"
            @update:model-value="onNullableSelect($event, handleChange)"
          >
            <FormControl>
              <SelectTrigger class="w-full">
                <SelectValue placeholder="Tanpa tautan kegiatan" />
              </SelectTrigger>
            </FormControl>
            <SelectContent>
              <SelectItem value="NONE">Tanpa tautan kegiatan</SelectItem>
              <SelectItem
                v-for="act in activities"
                :key="act.id"
                :value="act.id"
              >
                {{ act.title }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingField>
      </div>
    </div>

    <LetterPrintOptionsBox :disabled="disabled" />

    <FloatingField
      v-slot="{ componentField }"
      name="notes"
      label="Catatan Internal (Tidak Dicetak)"
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          rows="2"
          maxlength="2000"
          :disabled="disabled"
        />
      </FormControl>
    </FloatingField>
  </div>
</template>
