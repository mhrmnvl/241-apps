<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Switch } from '@mts241alikhlash/ui/switch'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import { POLICY_SWITCH_FIELDS } from '@/features/exam-shared/examPolicyFields'
import {
  examCategoryLabel,
  examTypeLabel,
  type ExamType,
} from '@/features/exam-shared/examType'
import type { ExamPolicyPreset } from '../api/examPresetApi'
import type {
  PresetNumberKey,
  PresetSwitchKey,
} from '../composables/usePresetSettings'

defineProps<{
  presets: ExamPolicyPreset[]
  savingType: ExamType | null
}>()

const emit = defineEmits<{
  save: [preset: ExamPolicyPreset]
  updateNumber: [type: ExamType, key: PresetNumberKey, value: number]
  updateSwitch: [type: ExamType, key: PresetSwitchKey, value: boolean]
}>()

interface NumberColumn {
  key: PresetNumberKey
  header: string
  ariaPrefix: string
  min: number
  max: number
  width: string
}

const NUMBER_COLUMNS: NumberColumn[] = [
  {
    key: 'violationLimit',
    header: 'Batas Pelanggaran',
    ariaPrefix: 'Batas pelanggaran',
    min: 1,
    max: 10,
    width: 'w-20',
  },
  {
    key: 'focusThresholdMs',
    header: 'Hilang Fokus (ms)',
    ariaPrefix: 'Hilang fokus',
    min: 3000,
    max: 60000,
    width: 'w-24',
  },
  {
    key: 'heartbeatIntervalMs',
    header: 'Detak Sesi (ms)',
    ariaPrefix: 'Detak sesi',
    min: 10000,
    max: 120000,
    width: 'w-24',
  },
  {
    key: 'gapRecordedMs',
    header: 'Jeda Putus (ms)',
    ariaPrefix: 'Jeda putus',
    min: 30000,
    max: 600000,
    width: 'w-24',
  },
  {
    key: 'gapTokenMs',
    header: 'Jeda Token (ms)',
    ariaPrefix: 'Jeda token',
    min: 30000,
    max: 3600000,
    width: 'w-28',
  },
  {
    key: 'gapViolationFrom',
    header: 'Putus Jadi Pelanggaran',
    ariaPrefix: 'Putus jadi pelanggaran',
    min: 1,
    max: 5,
    width: 'w-20',
  },
  {
    key: 'tokenSlotSeconds',
    header: 'Slot Token (detik)',
    ariaPrefix: 'Slot token',
    min: 300,
    max: 3600,
    width: 'w-20',
  },
  {
    key: 'lateToleranceMinutes',
    header: 'Toleransi terlambat (menit)',
    ariaPrefix: 'Toleransi terlambat',
    min: 0,
    max: 120,
    width: 'w-20',
  },
  {
    key: 'minSubmitMinutes',
    header: 'Minimal sebelum kumpul (menit)',
    ariaPrefix: 'Minimal sebelum kumpul',
    min: 0,
    max: 180,
    width: 'w-20',
  },
]

function onNumberInput(
  type: ExamType,
  key: PresetNumberKey,
  event: Event,
): void {
  const raw = (event.target as HTMLInputElement).value
  emit('updateNumber', type, key, raw === '' ? Number.NaN : Number(raw))
}
</script>

<template>
  <div class="overflow-x-auto rounded-md border">
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead>Jenis</TableHead>
          <TableHead>Kategori</TableHead>
          <TableHead
            v-for="column in NUMBER_COLUMNS"
            :key="column.key"
          >
            {{ column.header }}
          </TableHead>
          <TableHead
            v-for="field in POLICY_SWITCH_FIELDS"
            :key="field.key"
          >
            {{ field.label }}
          </TableHead>
          <TableHead>Aksi</TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow
          v-for="item in presets"
          :key="item.type"
        >
          <TableCell class="font-medium">
            {{ examTypeLabel(item.type) }}
          </TableCell>
          <TableCell class="text-muted-foreground">
            {{ examCategoryLabel(item.category) }}
          </TableCell>
          <TableCell
            v-for="column in NUMBER_COLUMNS"
            :key="column.key"
          >
            <input
              :value="item.policy[column.key]"
              type="number"
              :min="column.min"
              :max="column.max"
              :aria-label="`${column.ariaPrefix} ${examTypeLabel(item.type)}`"
              :class="[column.width, 'rounded border px-2 py-1']"
              @input="onNumberInput(item.type, column.key, $event)"
            />
          </TableCell>
          <TableCell
            v-for="field in POLICY_SWITCH_FIELDS"
            :key="field.key"
          >
            <Switch
              :model-value="item.policy[field.key]"
              :aria-label="`${field.label} ${examTypeLabel(item.type)}`"
              @update:model-value="
                emit('updateSwitch', item.type, field.key, $event)
              "
            />
          </TableCell>
          <TableCell>
            <Button
              :data-test="`save-preset-${item.type}`"
              :disabled="savingType === item.type"
              @click="emit('save', item)"
            >
              {{ savingType === item.type ? 'Menyimpan…' : 'Simpan' }}
            </Button>
          </TableCell>
        </TableRow>
      </TableBody>
    </Table>
  </div>
</template>
