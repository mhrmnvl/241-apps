<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  type AcceptableValue,
} from '@mts241alikhlash/ui/select'
import type {
  Classroom,
  ClassroomEnrollment,
} from '@/features/academic/classroom'

defineProps<{
  idPrefix: string
  classroomId: string
  classrooms: Classroom[]
  candidates: ClassroomEnrollment[]
  picked: Set<string>
}>()

const emit = defineEmits<{
  'update:classroomId': [value: string]
  toggle: [enrollmentId: string, checked: boolean]
  addPicked: []
}>()

function asStr(val: AcceptableValue): string {
  return typeof val === 'string' ? val : ''
}
</script>

<template>
  <section class="space-y-2">
    <h3 class="text-sm font-medium">Tambah dari kelas</h3>
    <FloatingLabelField
      label="Kelas"
      :for="`${idPrefix}-classroom`"
      class="w-fit min-w-36"
      floating
    >
      <Select
        :model-value="classroomId"
        @update:model-value="(val) => emit('update:classroomId', asStr(val))"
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

    <div
      v-if="candidates.length > 0"
      class="space-y-2"
    >
      <div class="max-h-48 space-y-1 overflow-y-auto rounded-md border p-2">
        <label
          v-for="e in candidates"
          :key="e.id"
          class="flex items-center gap-2 text-sm"
        >
          <Checkbox
            :model-value="picked.has(e.id)"
            @update:model-value="(v) => emit('toggle', e.id, v === true)"
          />
          {{ e.student?.user?.profile?.name ?? '-' }}
          <span class="text-muted-foreground">{{ e.student?.nis }}</span>
        </label>
      </div>
      <Button
        type="button"
        variant="outline"
        size="sm"
        :disabled="picked.size === 0"
        @click="emit('addPicked')"
      >
        Tambah {{ picked.size || '' }} siswa
      </Button>
    </div>
    <p
      v-else-if="classroomId"
      class="text-sm text-muted-foreground"
    >
      Semua siswa kelas ini sudah menjadi anggota.
    </p>
  </section>
</template>
