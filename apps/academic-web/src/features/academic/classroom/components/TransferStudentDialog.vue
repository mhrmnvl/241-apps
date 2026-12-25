<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { ArrowRightLeft } from '@lucide/vue'
import { AppCombobox } from '@mts241alikhlash/ui'
import type { ComboboxOption } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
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
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import { gradeText } from '@mts241alikhlash/web-shared/utils/grade'
import { formatEntityName } from '@mts241alikhlash/web-shared/utils/utils'
import type { Classroom, ClassroomEnrollment } from '../types'

const props = defineProps<{
  open: boolean
  enrollments: ClassroomEnrollment[]
  currentClassroomId: string
  classrooms: Classroom[]
  loading: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  transfer: [targetClassroomId: string, note?: string]
}>()

const targetClassroomId = ref('')
const note = ref('')

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    targetClassroomId.value = ''
    note.value = ''
  },
)

const classroomOptions = computed<ComboboxOption[]>(() =>
  props.classrooms
    .filter((c) => c.id !== props.currentClassroomId && c.isActive)
    .map((c) => ({
      value: c.id,
      label: `${gradeText(c.grade.name)} · ${c.displayName}`,
    })),
)

const canTransfer = computed(
  () =>
    Boolean(targetClassroomId.value) &&
    props.enrollments.length > 0 &&
    !props.loading,
)

function handleTransfer() {
  if (!canTransfer.value) return
  emit('transfer', targetClassroomId.value, note.value.trim() || undefined)
}
</script>

<template>
  <Dialog
    :open="open"
    :busy="loading"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle class="flex items-center gap-2">
          <ArrowRightLeft class="size-4" />
          Pindah Kelas
        </DialogTitle>
        <DialogDescription>
          Pindahkan {{ enrollments.length }} siswa ke kelas lain.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <div class="space-y-2">
          <Label>Siswa yang dipindahkan</Label>
          <div
            class="max-h-[140px] space-y-1 overflow-y-auto rounded-md border bg-muted/30 p-3"
          >
            <div
              v-for="enrollment in enrollments"
              :key="enrollment.id"
              class="flex items-center justify-between text-sm"
            >
              <span>
                {{
                  formatEntityName(
                    enrollment.student?.user?.profile?.name ?? '-',
                  )
                }}
              </span>
              <Badge variant="outline">
                {{ enrollment.student?.nis ?? '-' }}
              </Badge>
            </div>
          </div>
        </div>

        <FloatingLabelField
          label="Kelas Tujuan"
          required
          floating
        >
          <AppCombobox
            v-model="targetClassroomId"
            :options="classroomOptions"
            placeholder="Pilih kelas tujuan..."
            search-placeholder="Cari kelas..."
            empty-text="Kelas tidak ditemukan."
            :disabled="loading"
            :clearable="false"
          />
        </FloatingLabelField>

        <FloatingLabelField
          label="Catatan (opsional)"
          floating
        >
          <Input
            v-model="note"
            placeholder="Alasan pindah kelas..."
            :disabled="loading"
          />
        </FloatingLabelField>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="loading"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="!canTransfer"
          @click="handleTransfer"
        >
          <ArrowRightLeft
            v-if="!loading"
            class="size-4"
          />
          {{ loading ? 'Memindahkan...' : 'Pindahkan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
