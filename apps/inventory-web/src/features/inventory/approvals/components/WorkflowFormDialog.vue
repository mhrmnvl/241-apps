<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Plus, Trash2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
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
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Susun Alur Persetujuan</DialogTitle>
        <DialogDescription>
          Tentukan siapa yang menandatangani peminjaman, dan urutannya.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <div class="space-y-2">
          <Label for="wf-name">Nama Alur</Label>
          <Input
            id="wf-name"
            v-model="draft.name"
            placeholder="Persetujuan Peminjaman Aset"
            :disabled="isSubmitting"
          />
        </div>

        <div class="space-y-2">
          <Label for="wf-description">Keterangan</Label>
          <Input
            id="wf-description"
            v-model="draft.description"
            placeholder="Opsional"
            :disabled="isSubmitting"
          />
        </div>

        <div class="space-y-2">
          <Label>Tahapan</Label>
          <p class="text-xs text-muted-foreground">
            Isi dengan kode role penyetuju, mis. SARPRAS, KEPALA_MADRASAH. Tahap
            wajib harus diletakkan sebelum tahap opsional.
          </p>

          <div
            v-for="(step, index) in draft.steps"
            :key="index"
            class="space-y-2 rounded-lg border p-3"
          >
            <div class="flex items-center gap-2">
              <span
                class="w-14 shrink-0 text-xs font-semibold text-muted-foreground"
              >
                Tahap {{ index + 1 }}
              </span>
              <Input
                v-model="step.approverRoleCode"
                placeholder="Kode role penyetuju"
                :disabled="isSubmitting"
              />
              <Button
                type="button"
                variant="ghost"
                size="icon"
                aria-label="Hapus tahap"
                :disabled="isSubmitting || draft.steps.length === 1"
                @click="removeStep(index)"
              >
                <Trash2 class="size-4" />
              </Button>
            </div>

            <div
              v-if="index > 0"
              class="flex items-center gap-2 pl-16"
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
                Opsional: penyetuju sebelumnya memutuskan apakah tahap ini
                dilewati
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
        </div>

        <p
          v-if="activeWorkflow"
          class="text-xs text-muted-foreground"
        >
          Menyimpan akan menonaktifkan alur "{{ activeWorkflow.name }}".
          Pengajuan yang sedang berjalan tetap memakai alur lamanya.
        </p>

        <p
          v-if="formError"
          class="text-xs text-destructive"
        >
          {{ formError }}
        </p>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="isSubmitting"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="isSubmitting || formError !== ''"
          @click="handleSubmit"
        >
          {{ isSubmitting ? 'Menyimpan...' : 'Simpan Alur' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
