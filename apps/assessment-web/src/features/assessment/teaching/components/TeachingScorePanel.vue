<script setup lang="ts">
import { ServiceUnavailable } from '@mts241alikhlash/ui'
import { computed, ref, toRef } from 'vue'
import { AlertCircle, Loader2, Save } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { CardContent, CardFooter } from '@mts241alikhlash/ui/card'
import { toast } from 'vue-sonner'
import StudentScoreConfirmDialog from '@/features/assessment/student-score/components/StudentScoreConfirmDialog.vue'
import StudentScoreRosterTable from '@/features/assessment/student-score/components/StudentScoreRosterTable.vue'
import { useStudentScoreGrading } from '@/features/assessment/student-score'

const props = defineProps<{
  assessmentItemId: string
}>()

const emit = defineEmits<{
  saved: []
}>()

const { can } = useRoleGuard()
const canManage = computed(() =>
  can('student-scores.manage', 'student-scores.manage-assigned'),
)

const itemIdRef = toRef(props, 'assessmentItemId')
const confirmOpen = ref(false)

const {
  assessmentItem,
  roster,
  loading,
  failure,
  isSaving,
  formError,
  saveRoster,
} = useStudentScoreGrading(itemIdRef)

const scoredCount = computed(
  () =>
    roster.value.filter(
      (row) =>
        (row.score !== null && row.score !== undefined) ||
        (row.adjustedScore !== null && row.adjustedScore !== undefined),
    ).length,
)
const unscoredCount = computed(() => roster.value.length - scoredCount.value)
const notedCount = computed(
  () => roster.value.filter((row) => Boolean(row.note?.trim())).length,
)

async function handleSave() {
  const result = await saveRoster()
  if (result.success) {
    toast.success('Nilai siswa berhasil disimpan.')
    emit('saved')
  } else if ('empty' in result && result.empty) {
    toast.info('Belum ada nilai atau catatan untuk disimpan.')
  }
}

async function confirmSave() {
  confirmOpen.value = false
  await handleSave()
}
</script>

<template>
  <CardContent
    variant="standard"
    class="space-y-4"
  >
    <Alert
      v-if="formError"
      variant="destructive"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>{{ formError }}</AlertDescription>
    </Alert>

    <ServiceUnavailable
      v-if="failure.isLoadingError.value"
      subject="Nilai siswa"
      message="Terjadi kesalahan saat mengambil daftar nilai siswa."
      :retry="failure.refetch"
      :is-retrying="failure.isFetching.value"
    />

    <StudentScoreRosterTable
      v-else
      v-model:rows="roster"
      :loading="loading"
      :max-score="assessmentItem?.maxScore ?? 100"
      :readonly="!canManage"
    />
  </CardContent>

  <CardFooter
    v-if="roster.length > 0 && canManage"
    class="justify-between"
  >
    <p class="text-xs text-muted-foreground">
      <span class="font-medium text-foreground">{{ scoredCount }}</span>
      dari
      <span class="font-medium text-foreground">{{ roster.length }}</span>
      siswa sudah dinilai
    </p>

    <Button
      :disabled="isSaving || loading"
      @click="confirmOpen = true"
    >
      <Loader2
        v-if="isSaving"
        class="animate-spin"
      />
      <Save v-else />
      {{ isSaving ? 'Menyimpan...' : 'Simpan' }}
    </Button>
  </CardFooter>

  <StudentScoreConfirmDialog
    v-model:open="confirmOpen"
    :total-count="roster.length"
    :scored-count="scoredCount"
    :unscored-count="unscoredCount"
    :noted-count="notedCount"
    :is-saving="isSaving"
    @confirm="confirmSave"
  />
</template>
