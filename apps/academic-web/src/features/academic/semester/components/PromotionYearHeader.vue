<script setup lang="ts">
import {
  AlertCircle,
  ArrowRight,
  Check,
  GraduationCap,
  Loader2,
  Pencil,
} from '@lucide/vue'
import { RouterLink } from 'vue-router'
import { ConfirmButton } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { AcademicYearRef } from '../types'

defineProps<{
  academicYears: AcademicYearRef[]
  availableTargetYears: AcademicYearRef[]
  sourceAcademicYearId: string
  targetAcademicYearId: string
  selectedSourceYear: AcademicYearRef | null
  selectedTargetYear: AcademicYearRef | null
  isChoosingYears: boolean
  isLoadingRecommendations: boolean
  studentsWithoutTargetCount: number
  excludedGraduatingCount: number
  canCopyClassrooms: boolean
  isCopyingClassrooms: boolean
}>()

const emit = defineEmits<{
  'update:sourceAcademicYearId': [value: string]
  'update:targetAcademicYearId': [value: string]
  'update:isChoosingYears': [value: boolean]
  copyClassrooms: []
}>()
</script>

<template>
  <div class="space-y-4">
    <div
      v-if="!isChoosingYears"
      class="flex flex-col justify-between gap-3 rounded-md border bg-muted/20 px-4 py-3 sm:flex-row sm:items-center"
    >
      <div
        class="flex flex-wrap items-center justify-center gap-2 text-xs sm:justify-start"
      >
        <span class="font-medium text-muted-foreground">Siklus Kenaikan:</span>
        <span class="font-semibold text-foreground">
          {{ selectedSourceYear?.name ?? 'Tahun Aktif' }}
        </span>
        <ArrowRight class="size-3.5 shrink-0 text-muted-foreground" />
        <span
          v-if="selectedTargetYear"
          class="font-semibold text-foreground"
        >
          {{ selectedTargetYear.name }}
        </span>
        <span
          v-else
          class="font-medium text-destructive"
        >
          Tahun ajaran target belum dibuat
        </span>
      </div>

      <Button
        type="button"
        variant="outline"
        size="sm"
        class="shrink-0 self-center sm:self-auto"
        @click="emit('update:isChoosingYears', true)"
      >
        <Pencil class="size-3.5 text-muted-foreground" />
        Ubah Tahun
      </Button>
    </div>

    <div
      v-else
      class="flex flex-col justify-between gap-3 rounded-md border bg-muted/20 px-4 py-3 sm:flex-row sm:items-center"
    >
      <div
        class="flex flex-col items-center gap-2 sm:flex-row sm:items-center sm:gap-3"
      >
        <span class="shrink-0 text-xs font-medium text-muted-foreground">
          Siklus Kenaikan:
        </span>
        <div class="flex items-center gap-2 sm:gap-3">
          <Select
            :model-value="sourceAcademicYearId"
            @update:model-value="
              emit('update:sourceAcademicYearId', String($event))
            "
          >
            <SelectTrigger class="w-36 bg-background sm:w-40">
              <SelectValue placeholder="Tahun Asal" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="year in academicYears"
                :key="year.id"
                :value="year.id"
                class="text-xs"
              >
                {{ year.name }}
              </SelectItem>
            </SelectContent>
          </Select>

          <ArrowRight class="size-3.5 shrink-0 text-muted-foreground" />

          <Select
            :model-value="targetAcademicYearId"
            :disabled="!sourceAcademicYearId"
            @update:model-value="
              emit('update:targetAcademicYearId', String($event))
            "
          >
            <SelectTrigger class="w-36 bg-background sm:w-40">
              <SelectValue placeholder="Tahun Tujuan" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="year in availableTargetYears"
                :key="year.id"
                :value="year.id"
                class="text-xs"
              >
                {{ year.name }}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>
      </div>

      <Button
        type="button"
        variant="secondary"
        size="sm"
        class="shrink-0 self-center sm:self-auto"
        @click="emit('update:isChoosingYears', false)"
      >
        <Check class="size-3.5" />
        Selesai
      </Button>
    </div>

    <div
      v-if="!isLoadingRecommendations && studentsWithoutTargetCount > 0"
      class="flex flex-wrap items-start justify-between gap-3 rounded-md border border-warning/30 bg-warning-soft p-3 text-xs"
    >
      <div class="flex items-start gap-3">
        <AlertCircle class="mt-0.5 size-4 shrink-0 text-warning" />
        <p class="leading-relaxed">
          <strong>{{ studentsWithoutTargetCount }} siswa</strong> belum punya
          kelas tujuan,
          {{ selectedTargetYear?.name ?? 'tahun ajaran tujuan' }} belum punya
          kelas di tingkat yang mereka tuju. Salin kelas dari
          {{ selectedSourceYear?.name ?? 'tahun ini' }} untuk mengisinya.
        </p>
      </div>

      <ConfirmButton
        v-if="canCopyClassrooms"
        size="sm"
        variant="outline"
        :disabled="isCopyingClassrooms"
        :title="`Salin Kelas ke ${selectedTargetYear?.name ?? 'tahun ajaran tujuan'}?`"
        :description="`Semua kelas ${selectedSourceYear?.name ?? 'tahun ini'} dibuat juga di tahun ajaran tujuan. Kelas yang sudah ada dilewati.`"
        confirm-label="Salin Kelas"
        @confirm="emit('copyClassrooms')"
      >
        <Loader2
          v-if="isCopyingClassrooms"
          class="size-4 animate-spin"
        />
        Salin Kelas
      </ConfirmButton>
    </div>

    <div
      v-if="!isLoadingRecommendations && excludedGraduatingCount > 0"
      class="flex items-start gap-3 rounded-md border border-info/30 bg-info-soft p-3 text-xs"
    >
      <GraduationCap class="mt-0.5 size-4 shrink-0 text-info" />
      <div>
        <span class="font-semibold text-info">
          {{ excludedGraduatingCount }} siswa tingkat akhir tidak termasuk dalam
          kenaikan kelas ini.
        </span>
        <span class="ml-1 text-info">
          Kelulusan mereka dicatat terpisah lewat menu
          <RouterLink
            to="/academic/graduation"
            class="font-semibold underline underline-offset-2 hover:text-info"
          >
            Kelulusan
          </RouterLink>
          .
        </span>
      </div>
    </div>
  </div>
</template>
