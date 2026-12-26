<script setup lang="ts">
import { computed, watch } from 'vue'
import { AlertCircle, Loader2 } from '@lucide/vue'
import { FileDropzone } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { DialogBody, DialogFooter } from '@mts241alikhlash/ui/dialog'
import { RDM_MAX_SUMMATIVE_ITEMS, useRdmFill } from '../composables/useRdmFill'
import type { RdmKind } from '../types'
import RdmFillCandidatesList from './RdmFillCandidatesList.vue'
import RdmFillSummary from './RdmFillSummary.vue'

const props = defineProps<{
  open: boolean
  teachingAssignmentId: string
  kind?: RdmKind
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
}>()

const fill = useRdmFill(
  () => props.teachingAssignmentId,
  () => props.open,
  () => props.kind,
)

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      fill.reset()
      if (props.kind) fill.setTemplateKind(props.kind)
    }
  },
)

const canSubmit = computed(() => {
  if (
    !fill.selectedFile.value ||
    fill.fileError.value ||
    fill.isSubmitting.value ||
    fill.loadingCandidates.value
  ) {
    return false
  }
  if (fill.templateKind.value === 'sas') {
    return fill.sasCandidates.value.length === 1
  }
  return (
    fill.selectedIds.value.length > 0 &&
    fill.selectedIds.value.length <= RDM_MAX_SUMMATIVE_ITEMS
  )
})

function handleFileChange(event: Event) {
  const input = event.target instanceof HTMLInputElement ? event.target : null
  fill.setFile(input?.files?.[0] ?? null)
}

function handleResetFlow() {
  fill.reset()
  void fill.refetchCandidates()
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <DialogBody class="space-y-4">
      <form
        v-if="!fill.result.value"
        id="rdm-fill-form"
        class="space-y-4"
        @submit.prevent="fill.onSubmit"
      >
        <div class="space-y-1.5">
          <FileDropzone
            accept=".xlsx"
            hint="File .xlsx yang diunduh dari RDM (maksimal 2 MB)"
            placeholder="Pilih atau tarik template RDM (.xlsx)"
            :file-name="fill.selectedFile.value?.name ?? null"
            :disabled="fill.isSubmitting.value"
            :invalid="Boolean(fill.fileError.value)"
            clearable
            aria-label="Pilih template RDM"
            @change="handleFileChange"
            @clear="fill.setFile(null)"
          />
          <p
            v-if="fill.fileError.value"
            role="alert"
            class="text-control text-destructive"
          >
            {{ fill.fileError.value }}
          </p>
        </div>

        <div
          v-if="!kind"
          class="flex flex-wrap items-center justify-between gap-2"
        >
          <span class="text-control font-medium text-foreground">
            Jenis Template
          </span>
          <div class="flex items-center gap-2">
            <Button
              type="button"
              size="sm"
              :variant="
                fill.templateKind.value === 'summative' ? 'default' : 'outline'
              "
              @click="fill.setTemplateKind('summative')"
            >
              Sumatif
            </Button>
            <Button
              type="button"
              size="sm"
              :variant="
                fill.templateKind.value === 'sas' ? 'default' : 'outline'
              "
              @click="fill.setTemplateKind('sas')"
            >
              SAS
            </Button>
          </div>
        </div>

        <RdmFillCandidatesList
          :loading="fill.loadingCandidates.value"
          :template-kind="fill.templateKind.value"
          :summative-candidates="fill.summativeCandidates.value"
          :sas-candidates="fill.sasCandidates.value"
          :selected-ids="fill.selectedIds.value"
          :selection-error="fill.selectionError.value"
          @toggle="fill.toggleItem"
          @clear="fill.clearSelection"
        />

        <Alert
          v-if="fill.error.value"
          variant="destructive"
        >
          <AlertCircle class="size-4" />
          <AlertDescription>{{ fill.error.value }}</AlertDescription>
        </Alert>
      </form>

      <RdmFillSummary
        v-else
        :result="fill.result.value"
      />
    </DialogBody>

    <DialogFooter
      standard
      class="justify-between"
    >
      <template v-if="!fill.result.value">
        <Button
          type="button"
          variant="outline"
          :disabled="fill.isSubmitting.value"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="submit"
          form="rdm-fill-form"
          :disabled="!canSubmit"
        >
          <Loader2
            v-if="fill.isSubmitting.value"
            class="size-4 animate-spin"
          />
          {{ fill.isSubmitting.value ? 'Memproses...' : 'Isi Template' }}
        </Button>
      </template>
      <template v-else>
        <Button
          type="button"
          variant="outline"
          @click="handleResetFlow"
        >
          Isi Template Lain
        </Button>
        <Button
          type="button"
          @click="emit('update:open', false)"
        >
          Tutup
        </Button>
      </template>
    </DialogFooter>
  </div>
</template>
