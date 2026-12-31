<script setup lang="ts">
import { computed, reactive, watch } from 'vue'
import { Copy, Loader2 } from '@lucide/vue'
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
import {
  getRolloverSourceSemesters,
  getRolloverTargetSemesters,
  resolveDefaultRolloverPair,
} from '../logic/rolloverSemesters'
import type {
  RolloverSemesterPayload,
  RolloverSummary,
  Semester,
} from '../types'
import RolloverPairSelector from './RolloverPairSelector.vue'
import RolloverSummaryTable from './RolloverSummaryTable.vue'

const props = defineProps<{
  open: boolean
  semesters: Semester[]
  isRollingOver: boolean
  rolloverSummary: RolloverSummary | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  rollover: [payload: RolloverSemesterPayload]
}>()

const formData = reactive({
  sourceSemesterId: '',
  targetSemesterId: '',
})

const sourceOptions = computed(() =>
  getRolloverSourceSemesters(props.semesters),
)
const targetOptions = computed(() =>
  getRolloverTargetSemesters(props.semesters, formData.sourceSemesterId),
)

const sourceSemester = computed(() =>
  props.semesters.find((item) => item.id === formData.sourceSemesterId),
)
const targetSemester = computed(() =>
  props.semesters.find((item) => item.id === formData.targetSemesterId),
)

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    const pair = resolveDefaultRolloverPair(props.semesters)
    formData.sourceSemesterId = pair.sourceSemesterId
    formData.targetSemesterId = pair.targetSemesterId
  },
)

watch(
  () => formData.sourceSemesterId,
  (sourceId) => {
    const targets = getRolloverTargetSemesters(props.semesters, sourceId)
    if (!targets.some((item) => item.id === formData.targetSemesterId)) {
      formData.targetSemesterId = targets[0]?.id ?? ''
    }
  },
)

function handleConfirmRollover() {
  if (!formData.sourceSemesterId || !formData.targetSemesterId) return
  emit('rollover', {
    sourceSemesterId: formData.sourceSemesterId,
    targetSemesterId: formData.targetSemesterId,
  })
}
</script>

<template>
  <Dialog
    :open="open"
    :busy="isRollingOver"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Salin Data Semester</DialogTitle>
        <DialogDescription>
          Salin kelas, siswa, wali kelas, penugasan guru, KKM khusus kelas, dan
          jadwal dari semester Ganjil ke Genap pada tahun ajaran yang sama.
          Pengurus kelas dan anggota ekstrakurikuler perlu diisi ulang.
        </DialogDescription>
      </DialogHeader>

      <DialogBody>
        <RolloverSummaryTable
          v-if="rolloverSummary"
          :summary="rolloverSummary"
        />
        <RolloverPairSelector
          v-else
          v-model:source-semester-id="formData.sourceSemesterId"
          v-model:target-semester-id="formData.targetSemesterId"
          :source-options="sourceOptions"
          :target-options="targetOptions"
          :source-semester="sourceSemester"
          :target-semester="targetSemester"
          :disabled="isRollingOver"
        />
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <template v-if="rolloverSummary">
          <div />
          <Button
            type="button"
            @click="emit('update:open', false)"
          >
            Selesai
          </Button>
        </template>
        <template v-else>
          <Button
            type="button"
            variant="outline"
            :disabled="isRollingOver"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="button"
            :disabled="isRollingOver || !sourceSemester || !targetSemester"
            @click="handleConfirmRollover"
          >
            <Loader2
              v-if="isRollingOver"
              class="size-4 animate-spin"
            />
            <Copy
              v-else
              class="size-4"
            />
            {{ isRollingOver ? 'Memproses...' : 'Mulai Salin' }}
          </Button>
        </template>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
