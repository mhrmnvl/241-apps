<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref, useId, watch } from 'vue'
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
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import { toast } from 'vue-sonner'
import type { EmployeeRosterItem } from '@/features/academic/shared/roster/rosterApi'
import { extracurricularApi } from '../api/extracurricularApi'
import { extracurricularFormSchema } from '../schemas/extracurricularSchema'
import type { Extracurricular, ScheduleDraft } from '../types'
import ExtracurricularBasicFields from './ExtracurricularBasicFields.vue'
import ExtracurricularScheduleRows from './ExtracurricularScheduleRows.vue'

const props = defineProps<{
  item: Extracurricular | null
  employees: EmployeeRosterItem[]
  canReadEmployees: boolean
}>()

const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ saved: [] }>()

const NONE = 'none'
const id = useId()
const saving = ref(false)
const name = ref('')
const supervisor = ref(NONE)
const description = ref('')
const schedules = ref<ScheduleDraft[]>([])
const nameError = ref<string | undefined>()
const descriptionError = ref<string | undefined>()
const scheduleErrors = ref<Record<number, string>>({})

watch(
  open,
  (isOpen) => {
    if (!isOpen) return
    name.value = props.item?.name ?? ''
    description.value = props.item?.description ?? ''
    supervisor.value = props.item?.supervisorEmployeeId ?? NONE
    schedules.value = (props.item?.schedules ?? []).map((s) => ({
      dayOfWeek: s.dayOfWeek,
      startTime: s.startTime,
      endTime: s.endTime,
      place: s.place ?? '',
    }))
    nameError.value = undefined
    descriptionError.value = undefined
    scheduleErrors.value = {}
  },
  { immediate: true },
)

function addSchedule() {
  schedules.value.push({
    dayOfWeek: 6,
    startTime: '14:00',
    endTime: '15:30',
    place: '',
  })
}

function updateSchedule(index: number, patch: Partial<ScheduleDraft>) {
  const target = schedules.value[index]
  if (!target) return
  schedules.value[index] = { ...target, ...patch }
}

function removeSchedule(index: number) {
  schedules.value.splice(index, 1)
}

function onSupervisorChange(val: AcceptableValue) {
  supervisor.value = typeof val === 'string' ? val : NONE
}

async function submit() {
  nameError.value = undefined
  descriptionError.value = undefined
  scheduleErrors.value = {}

  const parsed = extracurricularFormSchema.safeParse({
    name: name.value,
    supervisor: supervisor.value,
    description: description.value,
    schedules: schedules.value,
  })

  if (!parsed.success) {
    const nextErrors: Record<number, string> = {}
    for (const issue of parsed.error.issues) {
      if (issue.path[0] === 'name') nameError.value = issue.message
      if (issue.path[0] === 'description') {
        descriptionError.value = issue.message
      }
      if (issue.path[0] === 'schedules' && typeof issue.path[1] === 'number') {
        nextErrors[issue.path[1]] = issue.message
      }
    }
    scheduleErrors.value = nextErrors
    return
  }

  saving.value = true
  try {
    const payload = {
      name: parsed.data.name,
      description: parsed.data.description || null,
      supervisorEmployeeId:
        parsed.data.supervisor === NONE ? null : parsed.data.supervisor,
      schedules: parsed.data.schedules.map((s) => ({
        dayOfWeek: s.dayOfWeek,
        startTime: s.startTime,
        endTime: s.endTime,
        place: s.place || null,
      })),
    }
    if (props.item) await extracurricularApi.update(props.item.id, payload)
    else await extracurricularApi.create(payload)
    toast.success('Ekstrakurikuler disimpan.')
    emit('saved')
    open.value = false
  } catch (err) {
    toast.error(readServiceError(err, 'Gagal menyimpan ekstrakurikuler.'))
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="(value) => !saving && (open = value)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>
          {{ item ? 'Ubah Ekstrakurikuler' : 'Tambah Ekstrakurikuler' }}
        </DialogTitle>
        <DialogDescription>
          Nama, pembina, dan jadwal latihan ekstrakurikuler.
        </DialogDescription>
      </DialogHeader>

      <DialogBody>
        <form
          :id="`${id}-form`"
          class="space-y-4"
          @submit.prevent="submit"
        >
          <ExtracurricularBasicFields
            v-model:name="name"
            v-model:description="description"
            :id-prefix="id"
            :none-value="NONE"
            :supervisor="supervisor"
            :name-error="nameError"
            :description-error="descriptionError"
            :employees="employees"
            :can-read-employees="canReadEmployees"
            :saving="saving"
            @update:supervisor="onSupervisorChange"
          />

          <ExtracurricularScheduleRows
            :id-prefix="id"
            :schedules="schedules"
            :errors="scheduleErrors"
            :disabled="saving"
            @add="addSchedule"
            @remove="removeSchedule"
            @update="updateSchedule"
          />
        </form>
      </DialogBody>

      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="saving"
          @click="open = false"
        >
          Batal
        </Button>
        <Button
          type="submit"
          :form="`${id}-form`"
          :disabled="saving"
        >
          <Loader2
            v-if="saving"
            class="size-4 animate-spin"
          />
          Simpan
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
