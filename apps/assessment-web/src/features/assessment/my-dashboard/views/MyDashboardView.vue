<script setup lang="ts">
import { computed } from 'vue'
import { AlertCircle, LayoutDashboard } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import { assessmentErrorMessage } from '@/shared/api/errorMessage'
import EmployeeDashboard from '../components/EmployeeDashboard.vue'
import InstitutionDashboard from '../components/InstitutionDashboard.vue'
import StudentDashboard from '../components/StudentDashboard.vue'
import { useMyDashboardQuery } from '../composables/useMyDashboardQuery'
import { selectDashboardPanels } from '../logic/selectDashboardPanels'

const { can } = useRoleGuard()
const canReadOwn = computed(() => can('dashboards.read-own'))
const canReadInstitution = computed(() => can('dashboards.read'))
const needsPersonal = computed(
  () => canReadOwn.value && !canReadInstitution.value,
)

const query = useMyDashboardQuery(needsPersonal)
const dashboard = computed(() => query.data.value ?? null)
const loading = computed(() => query.isLoading.value)
const loadError = computed(() =>
  query.error.value
    ? assessmentErrorMessage(query.error.value, 'Gagal memuat dashboard.')
    : null,
)

const student = computed(() => dashboard.value?.student ?? null)
const employee = computed(() => dashboard.value?.employee ?? null)
const isWeeklyHoliday = computed(
  () => dashboard.value?.today.isWeeklyHoliday ?? false,
)
const todayDate = computed(() => dashboard.value?.today.date ?? undefined)
const panels = computed(() =>
  selectDashboardPanels(dashboard.value, canReadInstitution.value),
)
const defaultPanel = computed(() => panels.value[0]?.value ?? '')
const isDeciding = computed(
  () => needsPersonal.value && query.isPending.value,
)
</script>

<template>
  <InstitutionDashboard v-if="canReadInstitution" />

  <div
    v-else
    class="flex min-h-0 flex-1 flex-col"
  >
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Dasbor</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <div
          v-if="isDeciding"
          class="space-y-4"
        >
          <div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
            <Skeleton
              v-for="i in 3"
              :key="i"
              class="h-20 w-full rounded-lg"
            />
          </div>
          <div class="grid gap-4 lg:grid-cols-2">
            <Skeleton class="h-64 w-full rounded-lg" />
            <Skeleton class="h-64 w-full rounded-lg" />
          </div>
        </div>

        <template v-else>
          <Alert
            v-if="loadError"
            variant="destructive"
          >
            <AlertCircle class="size-4" />
            <AlertDescription>{{ loadError }}</AlertDescription>
          </Alert>

          <Empty v-if="panels.length === 0">
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <LayoutDashboard class="size-4" />
              </EmptyMedia>
              <EmptyTitle>Belum ada dasbor</EmptyTitle>
              <EmptyDescription>
                Belum ada dashboard untuk akun Anda.
              </EmptyDescription>
            </EmptyHeader>
          </Empty>

          <template v-else-if="panels.length === 1">
            <StudentDashboard
              v-if="defaultPanel === 'student' && student"
              :data="student"
              :is-weekly-holiday="isWeeklyHoliday"
              :loading="loading"
            />
            <EmployeeDashboard
              v-else-if="defaultPanel === 'employee' && employee"
              :data="employee"
              :is-weekly-holiday="isWeeklyHoliday"
              :loading="loading"
              :today-date="todayDate"
            />
          </template>

          <Tabs
            v-else
            :default-value="defaultPanel"
          >
            <TabsList>
              <TabsTrigger
                v-for="panel in panels"
                :key="panel.value"
                :value="panel.value"
              >
                {{ panel.label }}
              </TabsTrigger>
            </TabsList>

            <TabsContent
              v-if="student"
              value="student"
              class="mt-4"
            >
              <StudentDashboard
                :data="student"
                :is-weekly-holiday="isWeeklyHoliday"
                :loading="loading"
              />
            </TabsContent>
            <TabsContent
              v-if="employee"
              value="employee"
              class="mt-4"
            >
              <EmployeeDashboard
                :data="employee"
                :is-weekly-holiday="isWeeklyHoliday"
                :loading="loading"
                :today-date="todayDate"
              />
            </TabsContent>
          </Tabs>
        </template>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
