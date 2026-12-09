<script setup lang="ts">
import {
  DatePicker,
  FormattedNumberInput,
  TimePicker,
} from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import type { EthicsRule } from '@/features/counseling/ethics/types'
import StudentPickerField from '@/features/counseling/references/components/StudentPickerField.vue'
import { ETHICS_SEVERITY_LABELS } from '@/shared/labels'
import type { EthicsSeverity } from '../types'
import IncidentDetailFields from './IncidentDetailFields.vue'

defineProps<{
  isEditing: boolean
  studentLabel?: string
  ethicsRules: readonly EthicsRule[]
  disabled?: boolean
}>()

const emit = defineEmits<{
  ruleSelected: [ruleId: string]
}>()

const severityOptions: readonly EthicsSeverity[] = [
  'LIGHT',
  'MODERATE',
  'SEVERE',
]

function onRuleChange(
  next: AcceptableValue,
  handleChange: (val: string) => void,
) {
  if (typeof next !== 'string') return
  const resolved = next === 'NONE' ? '' : next
  handleChange(resolved)
  emit('ruleSelected', resolved)
}
</script>

<template>
  <div
    v-if="isEditing"
    class="rounded-md border bg-muted/30 px-3 py-2 text-sm"
  >
    <p class="text-xs text-muted-foreground">Santri</p>
    <p class="font-medium">{{ studentLabel || '-' }}</p>
  </div>
  <StudentPickerField
    v-else
    required
    :disabled="disabled"
  />

  <FloatingField
    v-slot="{ value, handleChange }"
    name="ethicsRuleId"
    label="Pasal Kode Etik"
    always-float
  >
    <Select
      :model-value="typeof value === 'string' && value ? value : 'NONE'"
      :disabled="disabled"
      @update:model-value="onRuleChange($event, handleChange)"
    >
      <FormControl>
        <SelectTrigger class="w-full">
          <SelectValue placeholder="Pilih aturan kode etik" />
        </SelectTrigger>
      </FormControl>
      <SelectContent>
        <SelectItem value="NONE">Tanpa rujukan kode etik</SelectItem>
        <SelectItem
          v-for="rule in ethicsRules"
          :key="rule.id"
          :value="rule.id"
        >
          {{ rule.code }} · {{ rule.title }} ({{ rule.points }} poin)
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingField>

  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingField
      v-slot="{ value, handleChange }"
      name="occurredOn"
      label="Tanggal Kejadian"
      always-float
      required
    >
      <FormControl>
        <DatePicker
          :model-value="typeof value === 'string' ? value : ''"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="occurredTime"
      label="Jam Kejadian"
      always-float
    >
      <FormControl>
        <TimePicker
          :model-value="typeof value === 'string' ? value : ''"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="severity"
      label="Tingkat Pelanggaran"
      always-float
      required
    >
      <Select
        :model-value="value"
        :disabled="disabled"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih tingkat" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="opt in severityOptions"
            :key="opt"
            :value="opt"
          >
            {{ ETHICS_SEVERITY_LABELS[opt] }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="points"
      label="Poin Pelanggaran"
      always-float
      required
    >
      <FormControl>
        <FormattedNumberInput
          :model-value="value"
          numeric
          suffix="poin"
          :disabled="disabled"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>
  </div>

  <IncidentDetailFields
    :is-editing="isEditing"
    :disabled="disabled"
  />
</template>
