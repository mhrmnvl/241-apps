<script setup lang="ts">
import { computed, ref } from 'vue'
import { Filter } from '@lucide/vue'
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
  type AcceptableValue,
} from '@mts241alikhlash/ui/select'
import type { Classroom } from '@/features/academic/classroom'
import type { Grade } from '@/features/academic/grade'

const props = defineProps<{
  gradeId: string
  classroomId: string
  grades: Grade[]
  classrooms: Classroom[]
  title?: string
  description?: string
  useDisplayName?: boolean
}>()

const emit = defineEmits<{
  'update:gradeId': [value: string]
  'update:classroomId': [value: string]
  reset: []
}>()

const isOpen = ref(false)

const activeCount = computed(() => {
  let count = 0
  if (props.gradeId !== 'all') count++
  if (props.classroomId !== 'all') count++
  return count
})

function onGradeChange(val: AcceptableValue) {
  emit('update:gradeId', typeof val === 'string' ? val : 'all')
}

function onClassroomChange(val: AcceptableValue) {
  emit('update:classroomId', typeof val === 'string' ? val : 'all')
}
</script>

<template>
  <div>
    <div class="hidden gap-3 lg:flex lg:items-center">
      <Select
        :model-value="gradeId"
        @update:model-value="onGradeChange"
      >
        <SelectTrigger class="w-fit min-w-[145px]">
          <SelectValue placeholder="Pilih tingkat" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="all">Semua Tingkat</SelectItem>
          <SelectItem
            v-for="lvl in grades"
            :key="lvl.id"
            :value="lvl.id"
          >
            {{ lvl.name }}
          </SelectItem>
        </SelectContent>
      </Select>

      <Select
        :model-value="classroomId"
        @update:model-value="onClassroomChange"
      >
        <SelectTrigger class="w-fit min-w-[140px]">
          <SelectValue placeholder="Pilih kelas" />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value="all">Semua Kelas</SelectItem>
          <SelectItem
            v-for="cls in classrooms"
            :key="cls.id"
            :value="cls.id"
          >
            {{ useDisplayName ? cls.displayName : cls.code }}
          </SelectItem>
        </SelectContent>
      </Select>
    </div>

    <div class="flex flex-col gap-3 lg:hidden">
      <Button
        variant="outline"
        class="relative w-full justify-center"
        @click="isOpen = true"
      >
        <Filter class="size-4" />
        {{ title ?? 'Filter Siswa' }}
        <span
          v-if="activeCount > 0"
          class="absolute -top-1.5 -right-1.5 flex size-4 items-center justify-center rounded-full bg-primary text-xs font-medium text-primary-foreground"
        >
          {{ activeCount }}
        </span>
      </Button>
    </div>

    <Dialog v-model:open="isOpen">
      <DialogContent size="md">
        <DialogHeader standard>
          <DialogTitle>{{ title ?? 'Filter Siswa' }}</DialogTitle>
          <DialogDescription>
            {{
              description ??
              'Saring daftar siswa berdasarkan tingkat dan kelas.'
            }}
          </DialogDescription>
        </DialogHeader>

        <DialogBody class="space-y-4">
          <FloatingLabelField
            label="Tingkat"
            for="mobile-filter-grade"
            always-float
          >
            <Select
              :model-value="gradeId"
              @update:model-value="onGradeChange"
            >
              <SelectTrigger
                id="mobile-filter-grade"
                class="w-full"
              >
                <SelectValue placeholder="Pilih tingkat" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="all">Semua Tingkat</SelectItem>
                <SelectItem
                  v-for="lvl in grades"
                  :key="lvl.id"
                  :value="lvl.id"
                >
                  {{ lvl.name }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingLabelField>

          <FloatingLabelField
            label="Kelas"
            for="mobile-filter-classroom"
            always-float
          >
            <Select
              :model-value="classroomId"
              @update:model-value="onClassroomChange"
            >
              <SelectTrigger
                id="mobile-filter-classroom"
                class="w-full"
              >
                <SelectValue placeholder="Pilih kelas" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="all">Semua Kelas</SelectItem>
                <SelectItem
                  v-for="cls in classrooms"
                  :key="cls.id"
                  :value="cls.id"
                >
                  {{ useDisplayName ? cls.displayName : cls.code }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingLabelField>
        </DialogBody>

        <DialogFooter standard>
          <Button
            variant="outline"
            size="sm"
            @click="emit('reset')"
          >
            Atur Ulang
          </Button>
          <Button
            size="sm"
            @click="isOpen = false"
          >
            Tutup
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  </div>
</template>
