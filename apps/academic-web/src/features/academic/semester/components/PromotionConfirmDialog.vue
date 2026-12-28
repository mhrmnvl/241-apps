<script setup lang="ts">
import { AlertTriangle, Loader2 } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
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
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import type { PromotionPreviewResponse, PromotionPreviewRow } from '../types'

defineProps<{
  open: boolean
  isPreviewing: boolean
  isPromoting: boolean
  previewRows: PromotionPreviewRow[]
  promotionPreview: PromotionPreviewResponse | null
  summaryStats: { approved: number; declined: number; total: number }
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  execute: []
}>()
</script>

<template>
  <Dialog
    :open="open"
    :busy="isPromoting"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      class="sm:max-w-3xl"
    >
      <DialogHeader standard>
        <DialogTitle>Konfirmasi Kenaikan Kelas</DialogTitle>
        <DialogDescription>
          Periksa siswa yang naik dan yang tinggal, lalu konfirmasi.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="space-y-4">
        <Alert
          v-if="promotionPreview?.fullClasses.length"
          variant="destructive"
        >
          <AlertTriangle class="size-4" />
          <AlertTitle>Kapasitas kelas tidak cukup</AlertTitle>
          <AlertDescription>
            <ul>
              <li
                v-for="full in promotionPreview.fullClasses"
                :key="full.classroomId"
              >
                {{ full.classroomName }}: kapasitas {{ full.capacity }}, terisi
                {{ full.enrolled }}, masuk {{ full.incoming }}, kurang
                {{ full.missingSeats }} kursi
              </li>
            </ul>
            <p>Tambah kapasitas kelas atau pilih kelas lain.</p>
          </AlertDescription>
        </Alert>

        <div
          v-if="isPreviewing"
          class="flex items-center gap-2 text-sm text-muted-foreground"
        >
          <Loader2 class="size-4 animate-spin" />
          Memeriksa data yang akan diproses...
        </div>

        <div
          v-else
          class="overflow-x-auto rounded-md border bg-card"
        >
          <Table class="min-w-[600px]">
            <TableHeader>
              <TableRow>
                <TableHead class="w-[100px] text-center text-xs">NIS</TableHead>
                <TableHead class="text-xs">Nama Siswa</TableHead>
                <TableHead class="w-[90px] text-center text-xs">
                  Kelas Asal
                </TableHead>
                <TableHead class="w-[170px] text-center text-xs">
                  Kelas Tujuan
                </TableHead>
                <TableHead class="w-[110px] text-center text-xs">
                  Status
                </TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              <TableRow
                v-for="row in previewRows"
                :key="row.studentId"
                :class="{ 'bg-destructive-soft': !row.approved }"
                class="transition-colors"
              >
                <TableCell class="py-2 text-center text-xs text-foreground">
                  {{ row.nis }}
                </TableCell>
                <TableCell class="py-2">
                  <div class="text-xs font-medium text-foreground">
                    {{ row.studentName }}
                  </div>
                  <div
                    v-if="row.declineReason"
                    class="mt-0.5 text-xs italic text-destructive"
                  >
                    Alasan: {{ row.declineReason }}
                  </div>
                </TableCell>
                <TableCell class="py-2 text-center text-xs text-foreground">
                  {{ row.sourceClass }}
                </TableCell>
                <TableCell
                  class="py-2 text-center text-xs"
                  :class="
                    row.approved
                      ? 'text-foreground'
                      : 'font-medium text-destructive'
                  "
                >
                  {{ row.targetClass }}
                </TableCell>
                <TableCell
                  class="py-2 text-center text-xs font-medium"
                  :class="row.approved ? 'text-success' : 'text-destructive'"
                >
                  {{ row.approved ? 'Naik Kelas' : 'Tinggal Kelas' }}
                </TableCell>
              </TableRow>
            </TableBody>
          </Table>
        </div>
      </DialogBody>

      <DialogFooter
        standard
        class="flex-col justify-between gap-3 sm:flex-row sm:items-center"
      >
        <div class="mr-auto flex flex-wrap items-center gap-3 text-xs">
          <div
            v-if="
              (promotionPreview?.promotedCount ?? summaryStats.approved) > 0
            "
            class="flex items-center gap-1.5 font-medium text-success"
          >
            <div class="size-2 rounded-full bg-success" />
            {{ promotionPreview?.promotedCount ?? summaryStats.approved }} Naik
            Kelas
          </div>
          <div
            v-if="
              (promotionPreview?.repeatedCount ?? summaryStats.declined) > 0
            "
            class="flex items-center gap-1.5 font-medium text-warning"
          >
            <div class="size-2 rounded-full bg-warning" />
            {{ promotionPreview?.repeatedCount ?? summaryStats.declined }}
            Tinggal Kelas
          </div>
          <div class="text-muted-foreground">
            Total:
            <strong class="text-foreground">
              {{ promotionPreview?.totalStudents ?? summaryStats.total }}
            </strong>
            Siswa
          </div>
        </div>

        <div class="flex shrink-0 items-center justify-end gap-2">
          <Button
            type="button"
            variant="outline"
            :disabled="isPromoting"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="button"
            :disabled="
              isPromoting ||
              isPreviewing ||
              Boolean(promotionPreview?.fullClasses.length)
            "
            @click="emit('execute')"
          >
            <Loader2
              v-if="isPromoting"
              class="size-4 animate-spin"
            />
            Ya, Proses Sekarang
          </Button>
        </div>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
