<script setup lang="ts">
import { Calendar, Loader2 } from '@lucide/vue'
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
import type { GraduationPreviewRow } from '../types'

defineProps<{
  rows: GraduationPreviewRow[]
  approvedCount: number
  declinedCount: number
  totalCount: number
  formattedDate: string
  isGraduating: boolean
}>()

const open = defineModel<boolean>('open', { required: true })
const emit = defineEmits<{ confirm: [] }>()
</script>

<template>
  <Dialog
    v-model:open="open"
    :busy="isGraduating"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>Konfirmasi Kelulusan</DialogTitle>
        <DialogDescription>
          Periksa siswa yang lulus dan yang belum, lalu konfirmasi.
        </DialogDescription>
      </DialogHeader>

      <DialogBody>
        <div class="max-h-[55vh] overflow-auto rounded-md border">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead class="w-[120px] text-center text-xs">NIS</TableHead>
                <TableHead class="text-xs">Nama Siswa</TableHead>
                <TableHead class="w-[110px] text-center text-xs">
                  Kelas
                </TableHead>
                <TableHead class="w-[120px] text-center text-xs">
                  Status
                </TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              <TableRow
                v-for="row in rows"
                :key="row.studentId"
                :class="{ 'bg-destructive-soft': !row.approved }"
              >
                <TableCell class="text-center text-xs">{{ row.nis }}</TableCell>
                <TableCell>
                  <div class="text-xs font-medium">{{ row.studentName }}</div>
                  <div
                    v-if="row.declineReason"
                    class="mt-0.5 text-xs text-destructive italic"
                  >
                    Alasan: {{ row.declineReason }}
                  </div>
                </TableCell>
                <TableCell class="text-center text-xs">
                  {{ row.classroomName }}
                </TableCell>
                <TableCell
                  class="text-center text-xs font-medium"
                  :class="row.approved ? 'text-success' : 'text-destructive'"
                >
                  {{ row.approved ? 'Lulus' : 'Tidak Lulus' }}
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
        <div class="flex flex-wrap items-center gap-3 text-xs">
          <span class="font-medium text-success">
            {{ approvedCount }} Lulus
          </span>
          <span
            v-if="declinedCount > 0"
            class="font-medium text-warning"
          >
            {{ declinedCount }} Tidak Lulus
          </span>
          <span class="text-muted-foreground">Total: {{ totalCount }}</span>
          <span class="flex items-center gap-1 text-muted-foreground">
            <Calendar class="size-3.5" />
            {{ formattedDate }}
          </span>
        </div>

        <div class="flex items-center gap-2">
          <Button
            variant="outline"
            :disabled="isGraduating"
            @click="open = false"
          >
            Batal
          </Button>
          <Button
            :disabled="isGraduating"
            @click="emit('confirm')"
          >
            <Loader2
              v-if="isGraduating"
              class="size-4 animate-spin"
            />
            Ya, Proses Sekarang
          </Button>
        </div>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
