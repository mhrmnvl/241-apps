<script setup lang="ts">
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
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
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { useId } from 'vue'
import type { EnrollmentYearDto } from '../types'

defineProps<{
  open: boolean
  years: EnrollmentYearDto[]
  currentYear: EnrollmentYearDto | null
  doneCount: number
  syncPending: number
  acting: boolean
}>()

const yearId = defineModel<string>('yearId', { required: true })

const emit = defineEmits<{
  close: []
  openPreview: []
  openLock: []
  retrySync: []
}>()

const yearSelectId = useId()
</script>

<template>
  <Dialog
    :open="open"
    @update:open="(next) => !next && emit('close')"
  >
    <DialogContent
      data-test="nis-panel"
      size="md"
    >
      <DialogHeader standard>
        <div class="flex items-center justify-between gap-2">
          <DialogTitle>Penomoran NIS</DialogTitle>
          <Badge
            v-if="currentYear?.locked"
            variant="secondary"
          >
            NIS dikunci
          </Badge>
        </div>
        <DialogDescription>
          Kelola penomoran induk santri (NIS) tahun ajaran dan status
          sinkronisasi.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4 text-control">
        <div class="space-y-2">
          <p class="font-medium text-foreground">
            NIS tahun ajaran {{ currentYear?.academicYearName ?? '-' }}
          </p>
          <FloatingLabelField
            v-if="years.length > 1"
            label="Tahun Ajaran"
            :for="yearSelectId"
            floating
          >
            <Select v-model="yearId">
              <SelectTrigger
                :id="yearSelectId"
                class="w-full"
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem
                  v-for="year in years"
                  :key="year.academicYearId"
                  :value="year.academicYearId"
                >
                  {{ year.academicYearName ?? year.academicYearId }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingLabelField>
        </div>

        <Alert
          v-if="syncPending > 0"
          variant="destructive"
        >
          <AlertTitle>
            {{ syncPending }} santri belum diperbarui NIS-nya.
          </AlertTitle>
          <AlertDescription>
            Lakukan sinkronkan ulang agar nomor NIS tersimpan di data santri
            aktif.
          </AlertDescription>
        </Alert>

        <div
          class="space-y-1 rounded-lg border bg-muted/10 p-3.5 text-xs text-muted-foreground"
        >
          <p class="font-medium text-foreground">Format Penomoran:</p>
          <p>
            Tahun Ajaran (4 digit: misal 2627) + Tingkat (2 digit) + No. Urut
            alfabetis (3 digit).
          </p>
          <p
            v-if="currentYear?.locked"
            class="pt-1 font-medium text-warning"
          >
            Tahun ajaran ini sudah dikunci. Pendaftar baru yang diterima setelah
            kunci akan melanjutkan nomor urut tertinggi.
          </p>
        </div>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          @click="emit('close')"
        >
          Tutup
        </Button>

        <div class="flex flex-wrap items-center justify-end gap-2">
          <Button
            v-if="doneCount > 0 || syncPending > 0"
            variant="outline"
            :disabled="acting"
            @click="emit('retrySync')"
          >
            Sinkronkan santri
          </Button>
          <Button
            v-if="currentYear && !currentYear.locked"
            variant="outline"
            data-test="open-nis-lock"
            :disabled="acting"
            @click="emit('openLock')"
          >
            Kunci NIS
          </Button>
          <Button
            v-if="currentYear && !currentYear.locked"
            data-test="open-nis-preview"
            :disabled="acting"
            @click="emit('openPreview')"
          >
            Susun NIS
          </Button>
        </div>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
