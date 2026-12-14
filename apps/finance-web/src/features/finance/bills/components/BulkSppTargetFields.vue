<script setup lang="ts">
import { SearchInput } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type {
  ClassroomRefItem,
  GradeRefItem,
  StudentRefItem,
} from '../../shared/types'
import type { BulkTargetMode } from '../schemas/billSchemas'

defineProps<{
  targetMode: BulkTargetMode
  grades: GradeRefItem[]
  filteredClassrooms: ClassroomRefItem[]
  filteredStudents: StudentRefItem[]
  selectedUserIds: string[]
  userIdsError?: string
  submitting?: boolean
}>()

const emit = defineEmits<{
  selectTargetMode: [mode: BulkTargetMode]
  toggleStudent: [payload: { userId: string; checked: boolean }]
}>()

const studentSearch = defineModel<string>('studentSearch', { required: true })
</script>

<template>
  <div class="space-y-3 sm:col-span-2">
    <div
      role="group"
      aria-label="Target Santri"
      class="flex flex-wrap gap-2"
    >
      <Button
        type="button"
        :variant="targetMode === 'ALL' ? 'default' : 'outline'"
        :disabled="submitting"
        data-testid="bulk-target-all"
        @click="emit('selectTargetMode', 'ALL')"
      >
        Semua Santri Aktif
      </Button>
      <Button
        type="button"
        :variant="targetMode === 'GRADE' ? 'default' : 'outline'"
        :disabled="submitting"
        data-testid="bulk-target-grade"
        @click="emit('selectTargetMode', 'GRADE')"
      >
        Per Tingkat Kelas
      </Button>
      <Button
        type="button"
        :variant="targetMode === 'CLASSROOM' ? 'default' : 'outline'"
        :disabled="submitting"
        data-testid="bulk-target-classroom"
        @click="emit('selectTargetMode', 'CLASSROOM')"
      >
        Per Kelas
      </Button>
      <Button
        type="button"
        :variant="targetMode === 'MANUAL' ? 'default' : 'outline'"
        :disabled="submitting"
        data-testid="bulk-target-manual"
        @click="emit('selectTargetMode', 'MANUAL')"
      >
        Pilih Santri Manual
      </Button>
    </div>

    <FloatingField
      v-if="targetMode === 'GRADE'"
      v-slot="{ value, handleChange }"
      name="gradeId"
      label="Tingkat Kelas"
      required
    >
      <Select
        :model-value="typeof value === 'string' ? value : ''"
        :disabled="submitting"
        data-testid="bulk-spp-grade-select"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih tingkat kelas" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="grade in grades"
            :key="grade.id"
            :value="grade.id"
          >
            {{ grade.name ?? `Tingkat ${grade.level}` }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-if="targetMode === 'CLASSROOM'"
      v-slot="{ value, handleChange }"
      name="classroomId"
      label="Kelas"
      required
    >
      <Select
        :model-value="typeof value === 'string' ? value : ''"
        :disabled="submitting"
        data-testid="bulk-spp-classroom-select"
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih kelas" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="cls in filteredClassrooms"
            :key="cls.id"
            :value="cls.id"
          >
            {{ cls.name ?? cls.code }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <div
      v-if="targetMode === 'MANUAL'"
      class="space-y-2 rounded-md border p-3"
      data-testid="bulk-spp-manual-students"
    >
      <div class="flex flex-wrap items-center justify-between gap-2">
        <span class="font-medium text-foreground">
          Santri Terpilih ({{ selectedUserIds.length }})
        </span>
        <SearchInput
          v-model="studentSearch"
          class="sm:w-56"
          label="Cari santri"
        />
      </div>

      <div class="max-h-44 space-y-1.5 overflow-y-auto">
        <label
          v-for="stu in filteredStudents"
          :key="stu.userId"
          class="flex cursor-pointer items-center gap-2 rounded px-2 py-1 hover:bg-muted/50"
        >
          <Checkbox
            :model-value="selectedUserIds.includes(stu.userId)"
            :disabled="submitting"
            @update:model-value="
              (val) =>
                emit('toggleStudent', {
                  userId: stu.userId,
                  checked: Boolean(val),
                })
            "
          />
          <span class="text-control">
            {{ stu.fullName?.trim() || stu.nis }}
            <span class="text-muted-foreground tabular-nums">
              ({{ stu.nis }})
            </span>
          </span>
        </label>
      </div>

      <p
        v-if="userIdsError"
        role="alert"
        class="text-control text-destructive"
      >
        {{ userIdsError }}
      </p>
    </div>
  </div>
</template>
