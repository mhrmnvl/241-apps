<script setup lang="ts">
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
import ParticipantNumberFilterFields from './ParticipantNumberFilterFields.vue'

defineProps<{
  open: boolean
  gradeOptions: string[]
  classroomOptions: string[]
  activeFiltersCount: number
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  reset: []
}>()

const semesterId = defineModel<string>('semesterId', { required: true })
const grade = defineModel<string>('grade', { required: true })
const classroom = defineModel<string>('classroom', { required: true })
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Filter Nomor Peserta</DialogTitle>
        <DialogDescription>
          Pilih periode akademik, tingkat, dan kelas.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <ParticipantNumberFilterFields
          v-model:semester-id="semesterId"
          v-model:grade="grade"
          v-model:classroom="classroom"
          :grade-options="gradeOptions"
          :classroom-options="classroomOptions"
          full-width
        />
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="activeFiltersCount === 0"
          @click="emit('reset')"
        >
          Atur Ulang
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
