<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Plus, Trash2 } from '@lucide/vue'
import { FormDialog } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import {
  buildCreateWorkflowInput,
  validateWorkflowDraft,
} from '../schemas/approvalSchemas'
import type { WorkflowDraft } from '../schemas/approvalSchemas'
import type { ApprovalWorkflow, CreateWorkflowInput } from '../types'

const props = defineProps<{
  open: boolean
  activeWorkflow: ApprovalWorkflow | null
  isSubmitting: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: CreateWorkflowInput]
}>()

const draft = ref<WorkflowDraft>({
  name: '',
  description: '',
  steps: [],
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    draft.value = {
      name: 'Persetujuan Peminjaman Aset',
      description: '',
      steps: [
        { approverRoleCode: '', isMandatory: true },
        { approverRoleCode: '', isMandatory: false },
      ],
    }
  },
  { immediate: true },
)

const formError = computed(() => validateWorkflowDraft(draft.value))

function addStep() {
  draft.value.steps.push({ approverRoleCode: '', isMandatory: false })
}

function removeStep(index: number) {
  if (draft.value.steps.length <= 1) return
  draft.value.steps.splice(index, 1)
  if (draft.value.steps[0]) {
    draft.value.steps[0].isMandatory = true
  }
}

function handleSubmit() {
  if (formError.value !== '') return
  emit('submit', buildCreateWorkflowInput(draft.value))
}
</script>

<template>
  <FormDialog
    :open="open"
    title="Susun Alur Persetujuan"
    description="Tentukan siapa yang menandatangani peminjaman, dan urutannya."
    submit-label="Simpan Alur"
    submitting-label="Menyimpan..."
    :submitting="isSubmitting"
    :submit-disabled="formError !== ''"
    @update:open="emit('update:open', $event)"
    @submit="handleSubmit"
  >
    <FloatingLabelField
      label="Nama Alur"
      for="wf-name"
      required
      :floating="Boolean(draft.name)"
    >
      <Input
        id="wf-name"
        v-model="draft.name"
        :disabled="isSubmitting"
      />
    </FloatingLabelField>

    <FloatingLabelField
      label="Keterangan"
      for="wf-description"
      :floating="Boolean(draft.description)"
    >
      <Input
        id="wf-description"
        v-model="draft.description"
        :disabled="isSubmitting"
      />
    </FloatingLabelField>

    <p class="text-xs text-muted-foreground">
      Isi tahapan dengan kode role penyetuju, mis. INVENTORY_ADMIN,
      VICE_PRINCIPAL_FACILITIES. Tahap wajib harus diletakkan sebelum tahap
      opsional.
    </p>

    <div
      v-for="(step, index) in draft.steps"
      :key="index"
      class="space-y-2 rounded-lg border p-4"
    >
      <div class="flex items-center gap-2">
        <FloatingLabelField
          :label="`Kode role penyetuju tahap ${index + 1}`"
          :for="`wf-role-${index}`"
          required
          class="min-w-0 flex-1"
          :floating="Boolean(step.approverRoleCode)"
        >
          <Input
            :id="`wf-role-${index}`"
            v-model="step.approverRoleCode"
            :disabled="isSubmitting"
          />
        </FloatingLabelField>
        <Button
          type="button"
          variant="ghost"
          size="icon"
          :aria-label="`Hapus tahap ${index + 1}`"
          :disabled="isSubmitting || draft.steps.length === 1"
          @click="removeStep(index)"
        >
          <Trash2 class="size-4" />
        </Button>
      </div>

      <div
        v-if="index > 0"
        class="flex items-center gap-2"
      >
        <Checkbox
          :id="`wf-optional-${index}`"
          :model-value="!step.isMandatory"
          :disabled="isSubmitting"
          @update:model-value="step.isMandatory = $event !== true"
        />
        <Label
          :for="`wf-optional-${index}`"
          class="cursor-pointer text-xs font-normal text-muted-foreground"
        >
          Opsional: penyetuju sebelumnya memutuskan apakah tahap ini dilewati
        </Label>
      </div>
    </div>

    <Button
      type="button"
      variant="outline"
      size="sm"
      :disabled="isSubmitting"
      @click="addStep"
    >
      <Plus class="size-4" />
      Tambah Tahap
    </Button>

    <p
      v-if="activeWorkflow"
      class="text-xs text-muted-foreground"
    >
      Menyimpan akan menonaktifkan alur "{{ activeWorkflow.name }}". Pengajuan
      yang sedang berjalan tetap memakai alur lamanya.
    </p>

    <p
      v-if="formError"
      class="text-xs text-destructive"
    >
      {{ formError }}
    </p>
  </FormDialog>
</template>
