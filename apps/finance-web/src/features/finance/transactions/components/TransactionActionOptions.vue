<script setup lang="ts">
import { useId } from 'vue'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { Label } from '@mts241alikhlash/ui/label'

defineProps<{
  showWorkflowOptions: boolean
  canSubmit: boolean
  canApprove: boolean
  submitImmediately: boolean
  approveImmediately: boolean
  overBudgetRequired?: boolean
  confirmOverBudget: boolean
  submitting?: boolean
}>()

const emit = defineEmits<{
  'update:submitImmediately': [value: boolean]
  'update:approveImmediately': [value: boolean]
  'update:confirmOverBudget': [value: boolean]
}>()

const submitCheckboxId = useId()
const approveCheckboxId = useId()
const overBudgetCheckboxId = useId()
</script>

<template>
  <div
    v-if="showWorkflowOptions"
    class="space-y-2 rounded-md border px-3 py-2 sm:col-span-2"
  >
    <div
      v-if="canSubmit"
      class="flex items-center gap-2"
    >
      <Checkbox
        :id="submitCheckboxId"
        :model-value="submitImmediately"
        :disabled="approveImmediately || submitting"
        data-testid="submit-immediately-checkbox"
        @update:model-value="
          (val) => emit('update:submitImmediately', val === true)
        "
      />
      <Label
        :for="submitCheckboxId"
        class="cursor-pointer font-normal"
      >
        Simpan &amp; Ajukan Persetujuan
      </Label>
    </div>

    <div
      v-if="canApprove"
      class="flex items-center gap-2"
    >
      <Checkbox
        :id="approveCheckboxId"
        :model-value="approveImmediately"
        :disabled="submitting"
        data-testid="approve-immediately-checkbox"
        @update:model-value="
          (val) => emit('update:approveImmediately', val === true)
        "
      />
      <Label
        :for="approveCheckboxId"
        class="cursor-pointer font-normal"
      >
        Simpan &amp; Setujui Langsung
      </Label>
    </div>
  </div>

  <div
    v-if="overBudgetRequired"
    class="flex items-center gap-2 rounded-md border border-warning/30 bg-warning-soft px-3 py-2 sm:col-span-2"
  >
    <Checkbox
      :id="overBudgetCheckboxId"
      :model-value="confirmOverBudget"
      :disabled="submitting"
      @update:model-value="
        (val) => emit('update:confirmOverBudget', val === true)
      "
    />
    <Label
      :for="overBudgetCheckboxId"
      class="cursor-pointer font-normal"
    >
      Konfirmasi lanjutkan transaksi meskipun melebihi anggaran
    </Label>
  </div>
</template>
