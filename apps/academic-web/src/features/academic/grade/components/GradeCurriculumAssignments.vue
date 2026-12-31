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
  saving?: boolean
}>()

const {
  canReadAssignments,
  canUpdateAssignments,
  academicYears,
  curricula,
  isLoading,
  loadFailed,
  saveError,
  currentValue,
  hasPending,
  setPending,
  clearPending,
  saveAssignments,
} = useGradeCurriculumAssignments(
  () => props.gradeId,
  () => props.open,
)

defineExpose({ saveAssignments })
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

    <Alert
      v-else-if="loadFailed"
      variant="destructive"
      role="alert"
    >
      <AlertCircle class="size-4" />
      <AlertDescription
        >Daftar penetapan kurikulum gagal dimuat.</AlertDescription
      >
    </Alert>

    <div
      v-else
      class="space-y-2"
    >
      <div
        v-for="(ay, index) in academicYears"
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
            :disabled="!canUpdateAssignments || saving"
            @update:model-value="setPending(ay.id, $event)"
          >
            <SelectTrigger class="flex-1">
              <SelectValue placeholder="Pilih kurikulum..." />
            </SelectTrigger>
            <SelectContent>
              <SelectItem :value="NO_CURRICULUM">Tidak ada</SelectItem>
              <SelectItem
                v-for="c in curricula[index]?.data ?? []"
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
            variant="ghost"
            size="icon"
            class="shrink-0"
            aria-label="Batalkan perubahan kurikulum"
            :disabled="saving"
            @click="clearPending(ay.id)"
          >
            <X class="size-4" />
          </Button>
        </div>
      </div>

      <Alert
        v-if="saveError"
        variant="destructive"
        role="alert"
      >
        <AlertCircle class="size-4" />
        <AlertDescription>{{ saveError }}</AlertDescription>
      </Alert>

      <p
        v-if="academicYears.length === 0"
        class="text-xs text-muted-foreground"
      >
        Belum ada tahun ajaran.
      </p>
    </div>
  </div>
</template>
