<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { toast } from 'vue-sonner'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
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
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { ExamPackageSummary } from '@/features/exam-package/types'
import { useMakeupForm } from '../composables/useMakeupForm'
import { buildMakeupFormSchema } from '../schemas/makeupFormSchema'
import { examScheduleService } from '../services/examScheduleService'
import type { MakeupOrigin, MakeupReason } from '../types'
import { MAKEUP_REASONS, reasonLabel } from '../types'
import MakeupStudentSelector from './MakeupStudentSelector.vue'
import ScheduleWindowFields from './ScheduleWindowFields.vue'

const props = defineProps<{ open: boolean; schedule: MakeupOrigin }>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  created: [id: string]
}>()

const form = useMakeupForm(props.schedule)
const packages = ref<ExamPackageSummary[]>([])

const { handleSubmit, isSubmitting, values, setFieldValue } = useForm({
  validationSchema: buildMakeupFormSchema(props.schedule.endsAt),
  initialValues: {
    reason: form.reason.value,
    packageId: props.schedule.packageId ?? '',
    startDate: '',
    startTime: '',
    endDate: '',
    endTime: '',
    durationMinutes: props.schedule.durationMinutes,
  },
})

watch(
  values,
  (next) => {
    form.reason.value = (next.reason ?? 'SICK') as MakeupReason
    form.packageId.value = next.packageId ?? ''
    form.startDate.value = next.startDate ?? ''
    form.startTime.value = next.startTime ?? ''
    form.endDate.value = next.endDate ?? ''
    form.endTime.value = next.endTime ?? ''
    form.durationMinutes.value = next.durationMinutes ?? null
  },
  { deep: true, immediate: true },
)

watch(
  () => form.reason.value,
  (next) => setFieldValue('reason', next),
)

onMounted(async () => {
  void form.load()
  const all = await examScheduleService.loadPackages()
  const origin = all.find((item) => item.id === props.schedule.packageId)
  packages.value = origin
    ? all.filter(
        (item) =>
          item.subjectId === origin.subjectId &&
          item.gradeId === origin.gradeId,
      )
    : all
})

const onSubmit = handleSubmit(async () => {
  if (form.selected.value.size === 0) {
    form.error.value = 'Pilih minimal satu siswa'
    return
  }
  const created = await form.submit()
  if (created) {
    toast.success('Ujian susulan dibuat.')
    emit('created', created.id)
    emit('update:open', false)
  }
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>Buat Ujian Susulan</DialogTitle>
        <DialogDescription>
          {{ schedule.packageTitle }} · {{ schedule.classroomName ?? '-' }}
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <Alert
          v-if="form.error.value"
          variant="destructive"
        >
          <AlertDescription>{{ form.error.value }}</AlertDescription>
        </Alert>

        <MakeupStudentSelector
          :absentees="form.absentees.value"
          :loading="form.loading.value"
          :load-error="form.loadError.value"
          :selected="form.selected.value"
          :notes="form.notes.value"
          :reason-of="form.reasonOf"
          @select-all="form.selectAll()"
          @clear="form.clear()"
          @toggle="form.toggle($event)"
          @set-reason="form.setReason"
          @set-note="form.setNote"
        />

        <form
          id="makeup-form"
          class="grid gap-4 sm:grid-cols-2"
          @submit.prevent="onSubmit"
        >
          <FloatingField
            v-slot="{ value, handleChange }"
            name="reason"
            label="Alasan untuk semua"
          >
            <div class="content-start">
              <Select
                :model-value="typeof value === 'string' ? value : undefined"
                @update:model-value="handleChange"
              >
                <FormControl>
                  <SelectTrigger class="w-full">
                    <SelectValue />
                  </SelectTrigger>
                </FormControl>
                <SelectContent>
                  <SelectItem
                    v-for="option in MAKEUP_REASONS"
                    :key="option"
                    :value="option"
                  >
                    {{ reasonLabel(option) }}
                  </SelectItem>
                </SelectContent>
              </Select>
            </div>
          </FloatingField>
          <FloatingField
            v-slot="{ value, handleChange }"
            name="packageId"
            label="Paket"
            required
          >
            <div class="content-start">
              <Select
                :model-value="
                  typeof value === 'string' && value !== '' ? value : undefined
                "
                @update:model-value="handleChange"
              >
                <FormControl>
                  <SelectTrigger class="w-full">
                    <SelectValue />
                  </SelectTrigger>
                </FormControl>
                <SelectContent>
                  <SelectItem
                    v-for="item in packages"
                    :key="item.id"
                    :value="item.id"
                  >
                    {{ item.title }}
                  </SelectItem>
                </SelectContent>
              </Select>
            </div>
          </FloatingField>
          <ScheduleWindowFields />
        </form>
        <p class="text-control text-muted-foreground">
          Untuk ASTS dan ASAS, salin paketnya dan ganti sebagian soal agar soal
          susulan berbeda dari ujian utama.
        </p>
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="submit"
          form="makeup-form"
          :disabled="isSubmitting || form.saving.value"
        >
          {{
            form.selected.value.size > 0
              ? `Buat susulan (${form.selected.value.size})`
              : 'Buat susulan'
          }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
