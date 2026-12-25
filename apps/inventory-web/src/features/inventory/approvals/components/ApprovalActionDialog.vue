<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, watch } from 'vue'
import { Check, X } from '@lucide/vue'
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
import { buildApprovalActionInput } from '../schemas/approvalSchemas'
import type {
  ApprovalDecision,
  ApprovalStep,
  ApproveActionInput,
  PendingApproval,
} from '../types'

const props = defineProps<{
  open: boolean
  approval: PendingApproval | null
  isSubmitting: boolean
  canProcess: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  process: [payload: { id: string; data: ApproveActionInput }]
}>()

const note = ref('')
const forwardToNextApprover = ref(false)

watch(
  () => [props.open, props.approval] as const,
  ([isOpen]) => {
    if (!isOpen) return
    note.value = ''
    forwardToNextApprover.value = false
  },
  { immediate: true },
)

const nextStep = computed<ApprovalStep | undefined>(() => {
  const approval = props.approval
  if (!approval) return undefined
  return approval.workflow?.steps.find(
    (step) => step.stepSequence === approval.currentStepSequence + 1,
  )
})

const canChooseToForward = computed(
  () => nextStep.value !== undefined && !nextStep.value.isMandatory,
)

function submitAction(action: ApprovalDecision) {
  if (!props.approval || !props.canProcess) return
  emit('process', {
    id: props.approval.id,
    data: buildApprovalActionInput({
      action,
      note: note.value,
      forwardToNextApprover: forwardToNextApprover.value,
      canChooseToForward: canChooseToForward.value,
    }),
  })
}
</script>

<template>
  <Dialog
    :open="open"
    :busy="isSubmitting"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>
          Periksa Pengajuan ({{ approval?.details?.loanNumber ?? '-' }})
        </DialogTitle>
        <DialogDescription>
          Tinjau rincian peminjaman lalu setujui atau tolak pengajuan ini.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <div
          v-if="approval?.details"
          class="space-y-2 rounded-lg border p-4 text-sm"
        >
          <div class="flex justify-between gap-2">
            <span class="text-muted-foreground">Tujuan</span>
            <span class="font-medium">{{ approval.details.purpose }}</span>
          </div>
          <div class="flex justify-between gap-2">
            <span class="text-muted-foreground">Batas Kembali</span>
            <span class="font-medium">
              {{ formatDate(approval.details.expectedReturnDate) }}
            </span>
          </div>
          <div class="space-y-1">
            <span class="text-muted-foreground">Daftar Unit</span>
            <ul class="list-disc pl-5 text-xs">
              <li
                v-for="item in approval.details.items"
                :key="item.id"
              >
                {{ item.unit?.asset?.name ?? 'Aset' }}
                ({{ item.unit?.unitNumber ?? '-' }})
              </li>
            </ul>
          </div>
        </div>

        <div class="space-y-2">
          <Label for="approval-note">Catatan (Opsional)</Label>
          <Input
            id="approval-note"
            v-model="note"
            placeholder="Tambahkan catatan persetujuan atau alasan penolakan"
            :disabled="isSubmitting"
          />
        </div>

        <div
          v-if="canChooseToForward && nextStep"
          class="flex items-start gap-2 rounded-lg border p-3"
        >
          <Checkbox
            id="approval-forward"
            :model-value="forwardToNextApprover"
            :disabled="isSubmitting"
            @update:model-value="forwardToNextApprover = $event === true"
          />
          <Label
            for="approval-forward"
            class="cursor-pointer text-xs font-normal text-muted-foreground"
          >
            Teruskan ke tahap opsional berikutnya (Tahap
            {{ nextStep.stepSequence }}: {{ nextStep.approverRoleCode }})
          </Label>
        </div>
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
          Tutup
        </Button>
        <div
          v-if="canProcess"
          class="flex items-center gap-2"
        >
          <Button
            type="button"
            variant="destructive"
            :disabled="isSubmitting"
            @click="submitAction('REJECT')"
          >
            <X class="size-4" />
            Tolak
          </Button>
          <Button
            type="button"
            :disabled="isSubmitting"
            @click="submitAction('APPROVE')"
          >
            <Check class="size-4" />
            Setujui
          </Button>
        </div>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
