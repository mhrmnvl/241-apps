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
import { AcademicPeriodFilter, type Semester } from '@/features/lookup/semester'

defineProps<{
  semesters: Semester[]
}>()

const open = defineModel<boolean>('open', { required: true })
const semesterId = defineModel<string>('semesterId', { required: true })
</script>

<template>
  <Dialog v-model:open="open">
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Filter Bobot Penilaian</DialogTitle>
        <DialogDescription>
          Pilih tahun ajaran dan semester untuk menampilkan bobot penilaian.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <AcademicPeriodFilter
          v-model:semester-id="semesterId"
          :semesters="semesters"
          full-width
        />
      </DialogBody>
      <DialogFooter standard>
        <Button @click="open = false">Tutup</Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
