<script setup lang="ts">
import { Loader2, Pencil } from '@lucide/vue'
import { DatePicker, PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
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
  candidatesError,
  isFetchingCandidates,
  refetchCandidates,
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
  <PageCard title="Kelulusan">
    <ServiceUnavailable
      v-if="candidatesError"
      subject="Calon lulusan"
      :message="candidatesError"
      :retry="() => void refetchCandidates()"
      :is-retrying="isFetchingCandidates"
    />

    <template v-else>
      <dl class="grid gap-x-6 gap-y-3 rounded-md border p-4 sm:grid-cols-3">
        <div>
          <dt class="text-muted-foreground">Tahun Ajaran</dt>
          <dd class="font-medium">{{ graduationTerm?.name ?? '-' }}</dd>
        </div>
        <div>
          <dt class="text-muted-foreground">Total Calon</dt>
          <dd class="font-medium">{{ candidates.length }} siswa</dd>
        </div>
        <div>
          <dt class="text-muted-foreground">Tanggal Kelulusan</dt>
          <dd class="flex items-center gap-2 font-medium">
            <span :class="graduationDate ? '' : 'text-warning'">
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
          </dd>
        </div>
      </dl>

      <GraduationStudentTable
        :candidates="candidates"
        :is-loading="isLoadingCandidates"
        @update:decisions="(val) => (decisions = val)"
        @update:filter-class="(val) => (selectedClass = val)"
      />
    </template>

    <template
      v-if="selectedClass && summaryStats.total > 0 && !isLoadingCandidates"
      #footer
    >
      <div
        class="flex flex-wrap items-center gap-4 text-xs text-muted-foreground sm:mr-auto"
      >
        <span>
          Lulus:
          <strong class="text-foreground">{{ summaryStats.approved }}</strong>
        </span>
        <span>
          Tidak Lulus:
          <strong class="text-foreground">{{ summaryStats.declined }}</strong>
        </span>
        <span>
          Total:
          <strong class="text-foreground">{{ summaryStats.total }}</strong>
          Siswa
        </span>
      </div>
      <Button
        class="shrink-0"
        :disabled="!canGraduate"
        @click="openConfirmation"
      >
        <Loader2
          v-if="isGraduating"
          class="size-4 animate-spin"
        />
        Proses Kelulusan
      </Button>
    </template>

    <template #dialogs>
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
    </template>
  </PageCard>
</template>
