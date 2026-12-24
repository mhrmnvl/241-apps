<script setup lang="ts">
import { findActive } from '@mts241alikhlash/web-shared/utils/academic-period'
import { Loader2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { computed, watch } from 'vue'
import type { AcademicYearDto } from '../../shared/types'
import { waveSchema } from '../schemas/waveSchema'
import type { WaveFormPayload, WaveSummaryDto } from '../types'
import WaveFormFields from './WaveFormFields.vue'

const props = defineProps<{
  open: boolean
  wave: WaveSummaryDto | null
  academicYears: AcademicYearDto[]
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  save: [payload: WaveFormPayload]
}>()

const isEdit = computed(() => Boolean(props.wave))

const { values, handleSubmit, resetForm, setValues } = useForm({
  validationSchema: toTypedSchema(waveSchema),
  initialValues: {
    code: '',
    name: '',
    academicYearId: '',
    startDate: '',
    endDate: '',
    quota: 100,
    registrationFee: 0,
    description: '',
    isActive: true,
  },
})

watch(
  () => [props.open, props.wave] as const,
  ([isOpen, current]) => {
    if (!isOpen) return
    const activeYear = findActive(props.academicYears)?.id ?? ''
    resetForm({
      values: {
        code: current?.code ?? '',
        name: current?.name ?? '',
        academicYearId: current?.academicYearId ?? activeYear,
        startDate: current?.startDate ? current.startDate.slice(0, 10) : '',
        endDate: current?.endDate ? current.endDate.slice(0, 10) : '',
        quota: current?.quota ?? 100,
        registrationFee: current?.registrationFee ?? 0,
        description: current?.description ?? '',
        isActive: current?.isActive ?? true,
      },
    })
  },
  { immediate: true },
)

function handleRangeUpdate(range: { start?: string; end?: string }): void {
  setValues({ startDate: range.start ?? '', endDate: range.end ?? '' }, false)
}

const onSubmit = handleSubmit((parsed) => {
  emit('save', {
    code: parsed.code.trim(),
    name: parsed.name.trim(),
    academicYearId: parsed.academicYearId,
    startDate: parsed.startDate,
    endDate: parsed.endDate,
    quota: parsed.quota,
    registrationFee: parsed.registrationFee,
    description: parsed.description.trim() || null,
    isActive: parsed.isActive,
  })
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>
          {{ isEdit ? 'Ubah Gelombang' : 'Tambah Gelombang' }}
        </DialogTitle>
        <DialogDescription>
          Atur periode, kuota, dan biaya pendaftaran gelombang.
        </DialogDescription>
      </DialogHeader>

      <DialogBody>
        <form
          id="wave-form"
          class="space-y-2"
          @submit.prevent="onSubmit"
        >
          <WaveFormFields
            :academic-years="academicYears"
            :is-edit="isEdit"
            :is-saving="isSaving"
            :start-date="values.startDate ?? ''"
            :end-date="values.endDate ?? ''"
            @update:range="handleRangeUpdate"
          />
        </form>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="isSaving"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="submit"
          form="wave-form"
          :disabled="isSaving"
        >
          <Loader2
            v-if="isSaving"
            class="size-4 animate-spin"
          />
          {{ isSaving ? 'Menyimpan...' : 'Simpan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
