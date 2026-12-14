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
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { AcademicPeriodFilter, type Semester } from '@/features/lookup/semester'
import type { ExtracurricularScoreSummary } from '../types'

defineProps<{
  semesters: Semester[]
  items: ExtracurricularScoreSummary[]
  gradedCount: number
  totalCount: number
}>()

const emit = defineEmits<{ confirmSave: [] }>()
const filterOpen = defineModel<boolean>('filterOpen', { required: true })
const confirmOpen = defineModel<boolean>('confirmOpen', { required: true })
const semesterId = defineModel<string>('semesterId', { required: true })
const selectedId = defineModel<string>('selectedId', { required: true })
</script>

<template>
  <Dialog v-model:open="filterOpen">
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Filter</DialogTitle>
        <DialogDescription>
          Pilih tahun ajaran, semester, dan ekstrakurikuler.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-4">
        <AcademicPeriodFilter
          v-model:semester-id="semesterId"
          :semesters="semesters"
          full-width
        />
        <FloatingLabelField
          label="Ekstrakurikuler"
          for="ekskul-select-mobile"
          class="w-full"
          floating
        >
          <Select v-model="selectedId">
            <SelectTrigger
              id="ekskul-select-mobile"
              class="w-full"
            >
              <SelectValue placeholder="Pilih ekstrakurikuler" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="item in items"
                :key="item.id"
                :value="item.id"
              >
                {{ item.name }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingLabelField>
      </DialogBody>
      <DialogFooter
        standard
        class="justify-end"
      >
        <Button @click="filterOpen = false">Tutup</Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>

  <Dialog v-model:open="confirmOpen">
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Konfirmasi Simpan Nilai</DialogTitle>
        <DialogDescription>
          Nilai disimpan dan masuk ke data rapor.
        </DialogDescription>
      </DialogHeader>
      <DialogBody>
        <dl class="grid grid-cols-2 gap-3">
          <div class="flex flex-col gap-0.5">
            <dt class="text-muted-foreground">Sudah dinilai</dt>
            <dd class="font-medium">{{ gradedCount }} siswa</dd>
          </div>
          <div class="flex flex-col gap-0.5">
            <dt class="text-muted-foreground">Belum dinilai</dt>
            <dd class="font-medium">{{ totalCount - gradedCount }} siswa</dd>
          </div>
        </dl>
      </DialogBody>
      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          variant="outline"
          @click="confirmOpen = false"
        >
          Batal
        </Button>
        <Button @click="emit('confirmSave')">Simpan</Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
