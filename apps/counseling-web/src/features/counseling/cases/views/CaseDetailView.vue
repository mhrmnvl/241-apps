<script setup lang="ts">
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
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
  <PageCard
    :title="caseDetail?.title ?? 'Detail Kasus Konseling'"
    back-label="Kasus Konseling"
    @back="() => void router.push('/cases')"
  >
    <template #actions>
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
    </template>

    <ServiceUnavailable
      v-if="isError"
      subject="Detail kasus konseling"
      message="Kasus konseling tidak ditemukan atau gagal diambil."
      :retry="() => void refetch()"
    />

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
  </PageCard>
</template>
