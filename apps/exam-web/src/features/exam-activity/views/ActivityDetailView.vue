<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { CalendarCheck, PackagePlus, Users } from '@lucide/vue'
import { BackButton, DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { useRouteCategory } from '@/features/exam-shared/useRouteCategory'
import { activityScheduleColumns } from '../components/activityDetailColumns'
import ActivityDetailAutoStatus from '../components/ActivityDetailAutoStatus.vue'
import ActivityDetailSummary from '../components/ActivityDetailSummary.vue'
import ActivityPolicyCard from '../components/ActivityPolicyCard.vue'
import ActivityPolicyDialog from '../components/ActivityPolicyDialog.vue'
import ActivityStatusDialog from '../components/ActivityStatusDialog.vue'
import AssignClassroomsDialog from '../components/AssignClassroomsDialog.vue'
import AttachPackageDialog from '../components/AttachPackageDialog.vue'
import { useActivityDetail } from '../composables/useActivityDetail'

const route = useRoute()
const router = useRouter()
const activityId = computed(() => String(route.params.id ?? ''))
const { sectionPrefix } = useRouteCategory()
const state = useActivityDetail(activityId)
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
            label="Kembali ke Kegiatan"
            @click="router.push(`${sectionPrefix}/activities`)"
          />
          <CardTitle size="lg">
            {{ state.detail.value?.subjectName ?? 'Detail Kegiatan' }}
          </CardTitle>
        </div>
        <div
          v-if="state.detail.value && state.canManage.value"
          class="flex shrink-0 flex-wrap gap-2"
        >
          <Button
            v-if="state.detail.value.status === 'DRAFT'"
            @click="state.statusOpen.value = true"
          >
            <CalendarCheck class="size-4" />
            Bagikan jadwal
          </Button>
          <Button
            v-if="state.canAttach.value"
            variant="outline"
            @click="state.attachOpen.value = true"
          >
            <PackagePlus class="size-4" />
            Pasang paket
          </Button>
          <Button
            v-if="state.detail.value.status !== 'CLOSED'"
            variant="outline"
            @click="state.assignOpen.value = true"
          >
            <Users class="size-4" />
            Tetapkan kelas
          </Button>
        </div>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <div
          v-if="state.error.value !== null"
          role="alert"
          class="space-y-3 rounded-md border p-4"
        >
          <p class="text-control">{{ state.error.value }}</p>
          <Button
            variant="outline"
            @click="state.load"
          >
            Coba lagi
          </Button>
        </div>
        <p
          v-else-if="state.loading.value"
          class="text-control text-muted-foreground"
        >
          Memuat detail kegiatan…
        </p>

        <template v-else-if="state.detail.value">
          <ActivityDetailSummary
            :detail="state.detail.value"
            :is-offline="state.isOffline.value"
          />
          <ActivityDetailAutoStatus
            :detail="state.detail.value"
            :is-offline="state.isOffline.value"
            :can-attach="state.canAttach.value"
            :can-manage="state.canManage.value"
            :auto-status-saving="state.autoStatusSaving.value"
            :auto-status-error="state.autoStatusError.value"
            @toggle-auto-status="state.toggleAutoStatus"
          />
          <ActivityPolicyCard
            :policy="state.detail.value.policy"
            :can-manage-all="state.canManageAll.value"
            @edit="state.policyOpen.value = true"
          />
          <Card
            gap="none"
            class="shrink-0"
          >
            <CardHeader standard>
              <CardTitle size="md">Jadwal per Kelas</CardTitle>
            </CardHeader>
            <CardContent variant="standard">
              <DataTable
                mobile="cards"
                hide-pagination
                hide-per-page
                :columns="activityScheduleColumns"
                :data="state.sortedSchedules.value"
                :page-size="1000"
                :total-items="state.sortedSchedules.value.length"
                item-label="kelas"
              >
                <template #empty>
                  <DataTableEmpty
                    message="Belum ada jadwal kelas pada kegiatan ini."
                  />
                </template>
              </DataTable>
            </CardContent>
          </Card>
        </template>
      </CardContent>
      <CardFooter plain />
    </Card>

    <ActivityStatusDialog
      v-if="state.detail.value && state.statusOpen.value"
      v-model:open="state.statusOpen.value"
      :activity="state.detail.value"
      preset-status="SCHEDULED"
      @saved="state.load"
    />
    <AttachPackageDialog
      v-if="state.detail.value && state.attachOpen.value"
      v-model:open="state.attachOpen.value"
      :activity="state.detail.value"
      @attached="state.load"
    />
    <AssignClassroomsDialog
      v-if="state.detail.value && state.assignOpen.value"
      v-model:open="state.assignOpen.value"
      :activity="state.detail.value"
      :assigned-ids="state.assignedIds.value"
      @assigned="state.load"
    />
    <ActivityPolicyDialog
      v-if="state.detail.value && state.policyOpen.value"
      v-model:open="state.policyOpen.value"
      :activity-id="state.detail.value.id"
      :policy="state.detail.value.policy"
      @saved="state.onPolicySaved"
    />
  </div>
</template>
