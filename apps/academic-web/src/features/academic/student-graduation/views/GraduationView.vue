<script setup lang="ts">
import { Loader2, Pencil } from '@lucide/vue'
import { DatePicker } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Label } from '@mts241alikhlash/ui/label'
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from '@mts241alikhlash/ui/popover'
import BulkGraduationDialog from '../components/BulkGraduationDialog.vue'
import GraduationStudentTable from '../components/GraduationStudentTable.vue'
import { useGraduationWorkflow } from '../composables/useGraduationWorkflow'

const {
  candidates,
  graduationTerm,
  isLoadingCandidates,
  isGraduating,
  selectedClass,
  graduationDate,
  formattedGraduationDate,
  isDatePopoverOpen,
  decisions,
  showConfirmDialog,
  summaryStats,
  previewRows,
  canGraduate,
  openConfirmation,
  confirmGraduate,
} = useGraduationWorkflow()

function clearGraduationDate() {
  graduationDate.value = ''
  isDatePopoverOpen.value = false
}
</script>

<template>
  <div class="space-y-6 p-4 sm:p-6">
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Kelulusan</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="space-y-4"
      >
        <div class="space-y-2 rounded-xl border bg-muted/20 p-4 text-xs">
          <div class="flex items-center gap-2">
            <span class="w-[125px] shrink-0 text-muted-foreground">
              Tahun Ajaran
            </span>
            <span>:</span>
            <span>{{ graduationTerm?.name ?? 'Tahun Aktif' }}</span>
          </div>

          <div class="flex items-center gap-2">
            <span class="w-[125px] shrink-0 text-muted-foreground">
              Total Calon
            </span>
            <span>:</span>
            <span>{{ candidates.length }} Siswa</span>
          </div>

          <div class="flex items-center gap-2">
            <span class="w-[125px] shrink-0 text-muted-foreground">
              Tanggal Kelulusan
            </span>
            <span>:</span>
            <div class="flex items-center gap-2">
              <span
                :class="graduationDate ? '' : 'font-medium text-warning italic'"
              >
                {{ formattedGraduationDate }}
              </span>
              <Popover v-model:open="isDatePopoverOpen">
                <PopoverTrigger as-child>
                  <Button
                    variant="outline"
                    size="xs"
                  >
                    <Pencil class="size-3" />
                    {{ graduationDate ? 'Ubah' : 'Atur' }}
                  </Button>
                </PopoverTrigger>
                <PopoverContent
                  class="w-auto space-y-3 p-3"
                  align="start"
                >
                  <div class="space-y-1">
                    <Label class="text-xs font-medium">
                      Pilih Tanggal Kelulusan
                    </Label>
                    <DatePicker
                      v-model="graduationDate"
                      placeholder="Pilih Tanggal Lulus"
                      allow-future-dates
                      class="w-44"
                    />
                  </div>
                  <div class="flex items-center justify-between gap-2">
                    <Button
                      v-if="graduationDate"
                      variant="ghost"
                      size="xs"
                      @click="clearGraduationDate"
                    >
                      Hapus
                    </Button>
                    <div v-else />
                    <Button
                      size="xs"
                      @click="isDatePopoverOpen = false"
                    >
                      Selesai
                    </Button>
                  </div>
                </PopoverContent>
              </Popover>
            </div>
          </div>
        </div>

        <GraduationStudentTable
          :candidates="candidates"
          :is-loading="isLoadingCandidates"
          @update:decisions="(val) => (decisions = val)"
          @update:filter-class="(val) => (selectedClass = val)"
        />

        <div
          v-if="selectedClass && summaryStats.total > 0 && !isLoadingCandidates"
          class="flex flex-col items-center justify-between gap-4 border-t pt-4 sm:flex-row"
        >
          <div class="flex items-center gap-4 text-xs">
            <span class="text-muted-foreground">
              Lulus:
              <strong class="text-foreground">{{
                summaryStats.approved
              }}</strong>
            </span>
            <span class="text-muted-foreground">
              Tidak Lulus:
              <strong class="text-foreground">{{
                summaryStats.declined
              }}</strong>
            </span>
            <span class="text-muted-foreground">
              Total:
              <strong class="text-foreground">{{ summaryStats.total }}</strong>
              Siswa
            </span>
          </div>

          <Button
            :disabled="!canGraduate"
            @click="openConfirmation"
          >
            <Loader2
              v-if="isGraduating"
              class="size-4 animate-spin"
            />
            Proses Kelulusan
          </Button>
        </div>
      </CardContent>
    </Card>

    <BulkGraduationDialog
      v-model:open="showConfirmDialog"
      :rows="previewRows"
      :approved-count="summaryStats.approved"
      :declined-count="summaryStats.declined"
      :total-count="summaryStats.total"
      :formatted-date="formattedGraduationDate"
      :is-graduating="isGraduating"
      @confirm="confirmGraduate"
    />
  </div>
</template>
