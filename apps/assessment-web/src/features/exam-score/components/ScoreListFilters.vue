<script setup lang="ts">
import { useId } from 'vue'
import { AppCombobox } from '@mts241alikhlash/ui'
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
  periodOptions: ExamScoreOption[]
  gradeOptions: ExamScoreOption[]
  classroomOptions: ExamScoreOption[]
  subjectOptions: ExamScoreOption[]
}>()

const semesterId = defineModel<string>('semesterId', { required: true })
const periodKey = defineModel<string>('periodKey', { required: true })
const gradeId = defineModel<string>('gradeId', { required: true })
const classroomId = defineModel<string>('classroomId', { required: true })
const subjectId = defineModel<string>('subjectId', { required: true })

const filterId = useId()
</script>

<template>
  <div class="flex flex-col gap-2">
    <div
      class="flex items-end sm:[&>*:not(:first-child)]:-ml-px sm:[&>*:not(:first-child)_:is(button,input)]:rounded-l-none sm:[&>*:not(:last-child)_:is(button,input)]:rounded-r-none sm:[&>*:focus-within]:z-10"
    >
      <AcademicPeriodFilter
        v-if="canSemesters"
        v-model:semester-id="semesterId"
      />

      <FloatingLabelField
        label="Periode"
        :for="`${filterId}-period`"
        class="w-80 shrink-0"
        floating
      >
        <Select v-model="periodKey">
          <SelectTrigger
            :id="`${filterId}-period`"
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
    </div>

    <div
      class="flex items-end sm:[&>*:not(:first-child)]:-ml-px sm:[&>*:not(:first-child)_:is(button,input)]:rounded-l-none sm:[&>*:not(:last-child)_:is(button,input)]:rounded-r-none sm:[&>*:focus-within]:z-10"
    >
      <FloatingLabelField
        label="Tingkat"
        :for="`${filterId}-grade`"
        class="w-fit min-w-28"
        floating
      >
        <Select
          v-model="gradeId"
          :disabled="periodKey === ''"
        >
          <SelectTrigger
            :id="`${filterId}-grade`"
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
        :for="`${filterId}-classroom`"
        class="w-fit min-w-28"
        floating
      >
        <Select
          v-model="classroomId"
          :disabled="gradeId === ''"
        >
          <SelectTrigger
            :id="`${filterId}-classroom`"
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
        :for="`${filterId}-subject`"
        class="w-fit min-w-44 max-w-64 shrink-0"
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
    </div>
  </div>
</template>
