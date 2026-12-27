<script setup lang="ts">
import { computed, ref, toRef, watch } from 'vue'
import { ClipboardList, CloudUpload, FileCheck2, Lock, Send } from '@lucide/vue'
import {
  DataTable,
  DataTableEmpty,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '@mts241alikhlash/ui/tooltip'
import type { AssessmentItem } from '@/features/assessment/assessment-item'
import FinalScoreSendDialog from '@/features/assessment/final-score/components/FinalScoreSendDialog.vue'
import { RdmAccountButton, RdmPushDialog } from '@/features/assessment/rdm'
import type { TeachingAssignment } from '@/features/lookup/teaching-assignment'
import { useTeachingAssessment } from '../composables/useTeachingAssessment'
import TeachingSasTab from './TeachingSasTab.vue'
import TeachingSummativeTab from './TeachingSummativeTab.vue'
import {
  createTeachingAssessmentColumns,
  type StudentOverviewRow,
} from './teachingAssessmentColumns'

const props = defineProps<{
  assignment: TeachingAssignment
  summativeItems: AssessmentItem[]
  sasItems: AssessmentItem[]
  loadingItems: boolean
}>()

const emit = defineEmits<{ refresh: [] }>()

const viewMode = ref<'overview' | 'summative' | 'sas'>('overview')
const confirmSendOpen = ref(false)
const rdmOpen = ref(false)

watch(
  () => props.assignment.id,
  () => {
    viewMode.value = 'overview'
    confirmSendOpen.value = false
    rdmOpen.value = false
  },
)

const state = useTeachingAssessment(toRef(props, 'assignment'))

const rows = computed<StudentOverviewRow[]>(() =>
  (state.subjectData.value?.students ?? []).map((student, index) => ({
    ...student,
    id: student.enrollmentId,
    no: index + 1,
  })),
)

const columns = createTeachingAssessmentColumns()

async function handleRefresh() {
  emit('refresh')
  await state.invalidateScore()
}

async function confirmSend() {
  try {
    await state.submitScores()
    confirmSendOpen.value = false
    emit('refresh')
  } catch {
    return
  }
}
</script>

<template>
  <TeachingSummativeTab
    v-if="viewMode === 'summative'"
    :teaching-assignment-id="assignment.id"
    :items="summativeItems"
    :loading="loadingItems"
    :default-kktp="assignment.passingScore"
    show-back
    @back="viewMode = 'overview'"
    @refresh="handleRefresh"
  />

  <TeachingSasTab
    v-else-if="viewMode === 'sas'"
    :teaching-assignment-id="assignment.id"
    :items="sasItems"
    :loading="loadingItems"
    :default-kktp="assignment.passingScore"
    show-back
    @back="viewMode = 'overview'"
    @refresh="handleRefresh"
  />

  <Card
    v-else
    gap="none"
  >
    <CardHeader standard>
      <div class="flex min-w-0 items-center gap-2">
        <CardTitle size="md">Penilaian</CardTitle>
        <Badge
          v-if="state.submissionBadge.value"
          :variant="state.submissionBadge.value.variant"
        >
          <Lock
            v-if="state.isLocked.value"
            class="mr-1 size-3"
          />
          {{ state.submissionBadge.value.label }}
        </Badge>
      </div>
      <RdmAccountButton />
    </CardHeader>

    <CardContent variant="standard">
      <ServiceUnavailable
        v-if="state.scoresError.value"
        subject="Nilai kelas"
        :message="state.scoresError.value"
        :retry="() => void state.finalScoreQuery.refetch()"
        :is-retrying="state.finalScoreQuery.isFetching.value"
      />

      <DataTable
        v-else
        mobile="cards"
        :columns="columns"
        :data="rows"
        :is-loading="state.finalScoreQuery.isPending.value"
        item-label="siswa"
        hide-pagination
      >
        <template #filters>
          <Button @click="viewMode = 'summative'">
            <ClipboardList />Sumatif
          </Button>
          <Button
            class="bg-success text-success-foreground hover:bg-success/90 focus-visible:bg-success/90"
            @click="viewMode = 'sas'"
          >
            <FileCheck2 />ASAS
          </Button>
        </template>
        <template #header-right>
          <div
            v-if="state.canSubmit.value"
            class="flex flex-wrap items-center gap-2"
          >
            <Button
              v-if="
                state.canRdm.value &&
                state.rdmConfigured.value &&
                state.subjectData.value?.submission
              "
              variant="outline"
              @click="rdmOpen = true"
            >
              <CloudUpload />Kirim ke RDM
            </Button>
            <TooltipProvider :delay-duration="200">
              <Tooltip :disabled="!state.isLocked.value">
                <TooltipTrigger as-child>
                  <span
                    :tabindex="state.isLocked.value ? 0 : undefined"
                    class="inline-flex"
                    :class="state.isLocked.value && 'cursor-not-allowed'"
                  >
                    <Button
                      variant="outline"
                      :disabled="
                        state.isLocked.value ||
                        rows.length === 0 ||
                        state.submitting.value
                      "
                      @click="confirmSendOpen = true"
                    >
                      <Send />
                      {{
                        state.subjectData.value?.submission
                          ? 'Kirim Ulang'
                          : 'Kirim'
                      }}
                    </Button>
                  </span>
                </TooltipTrigger>
                <TooltipContent side="top">
                  Nilai terkunci. Minta wali kelas membuka kunci nilai terlebih
                  dahulu.
                </TooltipContent>
              </Tooltip>
            </TooltipProvider>
          </div>
        </template>
        <template #empty>
          <DataTableEmpty message="Belum ada siswa terdaftar." />
        </template>
      </DataTable>
    </CardContent>
  </Card>

  <FinalScoreSendDialog
    v-model:open="confirmSendOpen"
    :subject-name="assignment.subject?.name"
    :sending="state.submitting.value"
    @confirm="confirmSend"
  />

  <RdmPushDialog
    v-if="state.canRdm.value"
    v-model:open="rdmOpen"
    :teaching-assignment-id="assignment.id"
    :title="assignment.subject?.name ?? 'Mata Pelajaran'"
  />
</template>
