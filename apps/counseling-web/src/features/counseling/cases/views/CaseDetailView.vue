<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import CaseDetailHeaderDialogs from '../components/CaseDetailHeaderDialogs.vue'
import CaseLinkedIncidentsTab from '../components/CaseLinkedIncidentsTab.vue'
import CaseSessionsPanel from '../components/CaseSessionsPanel.vue'
import CaseSummaryBox from '../components/CaseSummaryBox.vue'
import { useCaseDetail } from '../composables/useCaseDetail'
import type { UpdateCaseInput } from '../types'

const route = useRoute()
const router = useRouter()
const { hasPermission } = useAuthSession()

const canUpdate = computed(() => hasPermission('counseling-cases.update'))
const canCreateLetter = computed(() =>
  hasPermission('counseling-letters.create'),
)
const canReadSensitiveSessions = computed(() =>
  hasPermission('counseling-sessions.read-sensitive'),
)

const caseId = computed(() => String(route.params.id ?? ''))
const {
  caseDetail,
  isPending,
  isError,
  refetch,
  employees,
  updateMutation,
  syncIncidentsMutation,
} = useCaseDetail(caseId)

useBreadcrumbs(() => [
  { title: 'Kasus Konseling', href: '/cases' },
  { title: caseDetail.value?.caseNumber ?? 'Detail Kasus' },
])

const activeTab = ref<'summary' | 'sessions'>('summary')
const editOpen = ref(false)
const editError = ref<string | null>(null)
const incidentsOpen = ref(false)
const incidentsError = ref<string | null>(null)

function openIncidents() {
  incidentsError.value = null
  incidentsOpen.value = true
}

async function handleUpdate(payload: { id: string; data: UpdateCaseInput }) {
  editError.value = null
  try {
    await updateMutation.mutateAsync(payload)
    editOpen.value = false
  } catch (err: unknown) {
    editError.value = readServiceError(
      err,
      'Gagal memperbarui kasus konseling.',
    )
  }
}

async function handleSyncIncidents(incidentIds: string[]) {
  incidentsError.value = null
  try {
    await syncIncidentsMutation.mutateAsync({ incidentIds })
    incidentsOpen.value = false
  } catch (err: unknown) {
    incidentsError.value = readServiceError(
      err,
      'Gagal menyinkronkan insiden kasus.',
    )
  }
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <div class="flex min-w-0 items-center gap-3">
          <BackButton
            label="Kasus Konseling"
            @click="() => void router.push('/cases')"
          />
          <CardTitle
            size="lg"
            class="truncate"
          >
            {{ caseDetail?.title ?? 'Detail Kasus Konseling' }}
          </CardTitle>
        </div>
        <CaseDetailHeaderDialogs
          v-if="caseDetail"
          v-model:edit-open="editOpen"
          v-model:incidents-open="incidentsOpen"
          :case-detail="caseDetail"
          :can-update="canUpdate"
          :can-create-letter="canCreateLetter"
          :employees="employees"
          :edit-submitting="updateMutation.isPending.value"
          :incidents-submitting="syncIncidentsMutation.isPending.value"
          :edit-error="editError"
          :incidents-error="incidentsError"
          @update-case="handleUpdate"
          @sync-incidents="handleSyncIncidents"
        />
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="isError"
          variant="destructive"
          role="alert"
        >
          <AlertTitle>Gagal memuat detail kasus konseling</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Kasus konseling tidak ditemukan atau gagal diambil.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <div
          v-else-if="isPending"
          class="space-y-4"
        >
          <Skeleton class="h-32 w-full rounded-lg" />
          <Skeleton class="h-48 w-full rounded-lg" />
        </div>

        <template v-else-if="caseDetail">
          <CaseSummaryBox :case-detail="caseDetail" />

          <Tabs v-model="activeTab">
            <TabsList>
              <TabsTrigger value="summary">
                Ringkasan &amp; Insiden Terkait ({{
                  caseDetail.linkedIncidents.length
                }})
              </TabsTrigger>
              <TabsTrigger
                v-if="canReadSensitiveSessions"
                value="sessions"
              >
                Catatan Sesi BK ({{ caseDetail.sessionCount }})
              </TabsTrigger>
            </TabsList>

            <TabsContent
              value="summary"
              class="mt-4"
            >
              <CaseLinkedIncidentsTab
                :incidents="caseDetail.linkedIncidents"
                :can-update="canUpdate"
                @manage-incidents="openIncidents"
              />
            </TabsContent>

            <TabsContent
              v-if="canReadSensitiveSessions"
              value="sessions"
              class="mt-4"
            >
              <CaseSessionsPanel
                v-if="canReadSensitiveSessions"
                :case-id="caseDetail.id"
                :employees="employees"
              />
            </TabsContent>
          </Tabs>
        </template>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
