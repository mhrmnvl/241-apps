<script setup lang="ts">
import { useId } from 'vue'
import { Printer } from '@lucide/vue'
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
import { RadioGroup, RadioGroupItem } from '@mts241alikhlash/ui/radio-group'
import type { GradingSchedule } from '@/features/exam-grading/types'
import { useStudentRecapPrintDialog } from '../composables/useStudentRecapPrintDialog'
import type { RecapPrintConfirmPayload } from '../documents/studentScoreRecap'
import type { SessionPerson } from '../services/gradingSheetService'
import StudentRecapScopeFields from './StudentRecapScopeFields.vue'
import StudentRecapStudentPicker from './StudentRecapStudentPicker.vue'

const props = defineProps<{
  open: boolean
  schedules: GradingSchedule[]
  initialGrade?: string
  knownScheduleId?: string
  knownPeople?: SessionPerson[]
  subjectOf: (schedule: GradingSchedule) => string
  printing?: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  confirm: [payload: RecapPrintConfirmPayload]
}>()

const scoreDocId = useId()
const detailDocId = useId()

const {
  docType,
  selectedSubject,
  selectedGrade,
  selectedClassId,
  studentScope,
  selectedStudentIds,
  loadingStudents,
  subjectOptions,
  gradeOptions,
  schedulesAfterGrade,
  activePeople,
  totalSessionCount,
  classOptionLabel,
  isStudentChecked,
  toggleStudent,
  selectAllStudents,
  clearStudents,
  canPickStudents,
  canSubmit,
  summaryText,
  submit,
} = useStudentRecapPrintDialog(props, (payload) => emit('confirm', payload))
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Cetak Rekap</DialogTitle>
        <DialogDescription>
          Pilih jenis dokumen dan cakupan data ujian yang akan dicetak.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-3">
        <div class="space-y-2">
          <p class="text-xs font-medium text-muted-foreground">Jenis Dokumen</p>
          <RadioGroup
            v-model="docType"
            class="gap-2"
          >
            <label
              :for="scoreDocId"
              class="flex cursor-pointer items-start gap-2 rounded-md border p-3 has-[[data-state=checked]]:border-primary has-[[data-state=checked]]:bg-primary/5"
            >
              <RadioGroupItem
                :id="scoreDocId"
                value="score"
                class="mt-0.5"
              />
              <span class="space-y-0.5">
                <span class="block text-sm font-medium">Rekap Nilai Siswa</span>
                <span class="block text-xs text-muted-foreground">
                  Tabel ringkas nilai per jenis soal dan total nilai per kelas.
                </span>
              </span>
            </label>
            <label
              :for="detailDocId"
              class="flex cursor-pointer items-start gap-2 rounded-md border p-3 has-[[data-state=checked]]:border-primary has-[[data-state=checked]]:bg-primary/5"
            >
              <RadioGroupItem
                :id="detailDocId"
                value="detail"
                class="mt-0.5"
              />
              <span class="space-y-0.5">
                <span class="block text-sm font-medium">
                  Detail Soal &amp; Jawaban (Per Siswa)
                </span>
                <span class="block text-xs text-muted-foreground">
                  Lembar lengkap soal, jawaban siswa, kunci, dan nilai per soal.
                </span>
              </span>
            </label>
          </RadioGroup>
        </div>

        <StudentRecapScopeFields
          v-model:selected-subject="selectedSubject"
          v-model:selected-grade="selectedGrade"
          v-model:selected-class-id="selectedClassId"
          :subject-options="subjectOptions"
          :grade-options="gradeOptions"
          :schedules-after-grade="schedulesAfterGrade"
          :class-option-label="classOptionLabel"
        />

        <StudentRecapStudentPicker
          v-if="canPickStudents"
          :student-scope="studentScope"
          :total-session-count="totalSessionCount"
          :selected-student-ids="selectedStudentIds"
          :loading-students="loadingStudents"
          :active-people="activePeople"
          :is-student-checked="isStudentChecked"
          @update:student-scope="studentScope = $event"
          @toggle-student="toggleStudent"
          @select-all="selectAllStudents"
          @clear="clearStudents"
        />

        <p
          class="rounded-md border bg-muted/30 px-3 py-2 text-xs text-muted-foreground"
        >
          {{ summaryText }}
        </p>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          variant="outline"
          :disabled="printing"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          :disabled="!canSubmit || printing"
          @click="submit"
        >
          <Printer class="size-4" />
          {{ printing ? 'Menyiapkan…' : 'Cetak' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
