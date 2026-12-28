<script setup lang="ts">
import { DatePicker } from '@mts241alikhlash/ui'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  type AcceptableValue,
} from '@mts241alikhlash/ui/select'
import type { Classroom } from '@/features/academic/classroom'
import type { CompetitionRef } from '../types'

defineProps<{
  idPrefix: string
  isEditing: boolean
  noneValue: string
  classroomId: string
  enrollmentId: string
  name: string
  fieldId: string
  levelId: string
  rank: string
  achievedOn: string
  studentError?: string
  nameError?: string
  classrooms: Classroom[]
  studentOptions: { id: string; name: string }[]
  fields: CompetitionRef[]
  levels: CompetitionRef[]
}>()

const emit = defineEmits<{
  chooseClassroom: [value: AcceptableValue]
  'update:enrollmentId': [value: string]
  'update:name': [value: string]
  'update:fieldId': [value: string]
  'update:levelId': [value: string]
  'update:rank': [value: string]
  'update:achievedOn': [value: string]
}>()

function asStr(val: AcceptableValue): string {
  return typeof val === 'string' ? val : ''
}
</script>

<template>
  <template v-if="!isEditing">
    <FloatingLabelField
      label="Kelas"
      :for="`${idPrefix}-classroom`"
      floating
    >
      <Select
        :model-value="classroomId"
        @update:model-value="(val) => emit('chooseClassroom', val)"
      >
        <SelectTrigger
          :id="`${idPrefix}-classroom`"
          class="w-full"
        >
          <SelectValue placeholder="Pilih kelas" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="c in classrooms"
            :key="c.id"
            :value="c.id"
          >
            {{ c.code }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingLabelField>

    <FloatingLabelField
      label="Siswa"
      :for="`${idPrefix}-student`"
      :error="studentError"
      required
      floating
    >
      <Select
        :model-value="enrollmentId"
        @update:model-value="(val) => emit('update:enrollmentId', asStr(val))"
      >
        <SelectTrigger
          :id="`${idPrefix}-student`"
          class="w-full"
        >
          <SelectValue placeholder="Pilih siswa" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="s in studentOptions"
            :key="s.id"
            :value="s.id"
          >
            {{ s.name }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingLabelField>
  </template>

  <FloatingLabelField
    label="Nama prestasi"
    :for="`${idPrefix}-name`"
    :error="nameError"
    :floating="Boolean(name)"
    class="sm:col-span-2"
    required
  >
    <Input
      :id="`${idPrefix}-name`"
      :model-value="name"
      maxlength="150"
      @update:model-value="(val) => emit('update:name', String(val))"
    />
  </FloatingLabelField>

  <FloatingLabelField
    label="Bidang lomba"
    :for="`${idPrefix}-field`"
    floating
  >
    <Select
      :model-value="fieldId"
      @update:model-value="(val) => emit('update:fieldId', asStr(val))"
    >
      <SelectTrigger
        :id="`${idPrefix}-field`"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem :value="noneValue">-</SelectItem>
        <SelectItem
          v-for="f in fields"
          :key="f.id"
          :value="f.id"
        >
          {{ f.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Tingkat lomba"
    :for="`${idPrefix}-level`"
    floating
  >
    <Select
      :model-value="levelId"
      @update:model-value="(val) => emit('update:levelId', asStr(val))"
    >
      <SelectTrigger
        :id="`${idPrefix}-level`"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem :value="noneValue">-</SelectItem>
        <SelectItem
          v-for="l in levels"
          :key="l.id"
          :value="l.id"
        >
          {{ l.name }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Peringkat"
    :for="`${idPrefix}-rank`"
    :floating="Boolean(rank)"
  >
    <Input
      :id="`${idPrefix}-rank`"
      :model-value="rank"
      maxlength="50"
      @update:model-value="(val) => emit('update:rank', String(val))"
    />
  </FloatingLabelField>

  <FloatingLabelField
    label="Tanggal"
    :for="`${idPrefix}-date`"
    floating
  >
    <DatePicker
      :id="`${idPrefix}-date`"
      :model-value="achievedOn"
      allow-future-dates
      @update:model-value="(val) => emit('update:achievedOn', val)"
    />
  </FloatingLabelField>
</template>
