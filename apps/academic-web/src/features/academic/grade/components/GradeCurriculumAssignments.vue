<script setup lang="ts">
import { AlertCircle, Loader2, X } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import {
  NO_CURRICULUM,
  useGradeCurriculumAssignments,
} from '../composables/useGradeCurriculumAssignments'

const props = defineProps<{
  gradeId: string
  open: boolean
}>()

const {
  canReadAssignments,
  canUpdateAssignments,
  academicYears,
  curricula,
  isLoading,
  savingCurriculum,
  currentValue,
  hasPending,
  setPending,
  clearPending,
  saveCurriculum,
} = useGradeCurriculumAssignments(
  () => props.gradeId,
  () => props.open,
)
</script>

<template>
  <div class="space-y-3 border-t pt-4">
    <div>
      <p class="text-sm font-medium">Kurikulum per Tahun Ajaran</p>
      <p class="mt-0.5 text-xs text-muted-foreground">
        Tetapkan kurikulum yang berlaku untuk tingkat ini di setiap tahun
        ajaran.
      </p>
    </div>

    <Alert
      v-if="!canReadAssignments"
      role="status"
      data-testid="grade-curriculum-permission-notice"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>
        Penetapan kurikulum tidak dapat ditampilkan karena akun Anda tidak
        memiliki izin membaca kurikulum atau tahun ajaran.
      </AlertDescription>
    </Alert>

    <div
      v-else-if="isLoading"
      class="flex justify-center py-4"
    >
      <Loader2 class="size-4 animate-spin text-muted-foreground" />
    </div>

    <div
      v-else
      class="space-y-2"
    >
      <div
        v-for="ay in academicYears"
        :key="ay.id"
        class="space-y-1.5"
      >
        <div class="flex items-center gap-1.5">
          <span class="text-xs font-medium text-foreground">{{ ay.name }}</span>
          <span
            v-if="ay.isActive"
            class="text-xs font-medium text-primary"
          >
            (Aktif)
          </span>
        </div>
        <div class="flex items-center gap-2">
          <Select
            :model-value="currentValue(ay.id)"
            :disabled="!canUpdateAssignments || savingCurriculum[ay.id]"
            @update:model-value="setPending(ay.id, $event)"
          >
            <SelectTrigger class="flex-1">
              <SelectValue placeholder="Pilih kurikulum..." />
            </SelectTrigger>
            <SelectContent>
              <SelectItem :value="NO_CURRICULUM">Tidak ada</SelectItem>
              <SelectItem
                v-for="c in curricula"
                :key="c.id"
                :value="c.id"
              >
                {{ c.name }}
              </SelectItem>
            </SelectContent>
          </Select>

          <Button
            v-if="canUpdateAssignments && hasPending(ay.id)"
            type="button"
            size="sm"
            class="shrink-0"
            :disabled="savingCurriculum[ay.id]"
            @click="void saveCurriculum(ay.id)"
          >
            <Loader2
              v-if="savingCurriculum[ay.id]"
              class="size-3 animate-spin"
            />
            Simpan
          </Button>
          <Button
            v-if="canUpdateAssignments && hasPending(ay.id)"
            type="button"
            variant="ghost"
            size="icon"
            class="shrink-0"
            aria-label="Batalkan perubahan kurikulum"
            :disabled="savingCurriculum[ay.id]"
            @click="clearPending(ay.id)"
          >
            <X class="size-4" />
          </Button>
        </div>
      </div>

      <p
        v-if="academicYears.length === 0"
        class="text-xs text-muted-foreground"
      >
        Belum ada tahun ajaran.
      </p>
    </div>
  </div>
</template>
