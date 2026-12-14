<script setup lang="ts">
import { useId } from 'vue'
import { AppCombobox } from '@mts241alikhlash/ui'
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
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { AcademicPeriodFilter } from '@/features/lookup/semester'
import type { ExamScoreOption } from '../types'

defineProps<{
  canSemesters: boolean
  activeFiltersCount: number
  periodOptions: ExamScoreOption[]
  gradeOptions: ExamScoreOption[]
  classroomOptions: ExamScoreOption[]
  subjectOptions: ExamScoreOption[]
}>()

const emit = defineEmits<{ reset: [] }>()

const open = defineModel<boolean>('open', { required: true })
const semesterId = defineModel<string>('semesterId', { required: true })
const periodKey = defineModel<string>('periodKey', { required: true })
const gradeId = defineModel<string>('gradeId', { required: true })
const classroomId = defineModel<string>('classroomId', { required: true })
const subjectId = defineModel<string>('subjectId', { required: true })

const mobileFilterId = useId()
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Filter Nilai Ujian</DialogTitle>
        <DialogDescription>
          Pilih tahun ajaran, semester, periode, tingkat, kelas, dan mata
          pelajaran.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <AcademicPeriodFilter
          v-if="canSemesters"
          v-model:semester-id="semesterId"
          full-width
        />

        <FloatingLabelField
          label="Periode"
          :for="`${mobileFilterId}-period`"
          floating
        >
          <Select v-model="periodKey">
            <SelectTrigger
              :id="`${mobileFilterId}-period`"
              class="w-full"
            >
              <SelectValue placeholder="Pilih periode" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="p in periodOptions"
                :key="p.value"
                :value="p.value"
              >
                {{ p.label }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>

        <FloatingLabelField
          label="Tingkat"
          :for="`${mobileFilterId}-grade`"
          floating
        >
          <Select
            v-model="gradeId"
            :disabled="periodKey === ''"
          >
            <SelectTrigger
              :id="`${mobileFilterId}-grade`"
              class="w-full"
            >
              <SelectValue placeholder="Pilih tingkat" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="g in gradeOptions"
                :key="g.value"
                :value="g.value"
              >
                {{ g.label }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>

        <FloatingLabelField
          label="Kelas"
          :for="`${mobileFilterId}-classroom`"
          floating
        >
          <Select
            v-model="classroomId"
            :disabled="gradeId === ''"
          >
            <SelectTrigger
              :id="`${mobileFilterId}-classroom`"
              class="w-full"
            >
              <SelectValue placeholder="Pilih kelas" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="c in classroomOptions"
                :key="c.value"
                :value="c.value"
              >
                {{ c.label }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>

        <FloatingLabelField
          label="Mata Pelajaran"
          :for="`${mobileFilterId}-subject`"
          floating
        >
          <AppCombobox
            v-model="subjectId"
            :clearable="false"
            :options="subjectOptions"
            :disabled="classroomId === ''"
            placeholder="Pilih mapel"
            search-placeholder="Cari mata pelajaran..."
            empty-text="Mata pelajaran tidak ditemukan."
          />
        </FloatingLabelField>
      </DialogBody>
      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          variant="outline"
          :disabled="activeFiltersCount === 0"
          @click="emit('reset')"
        >
          Atur Ulang
        </Button>
        <Button @click="open = false">Tutup</Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
