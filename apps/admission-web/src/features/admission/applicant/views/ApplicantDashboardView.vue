<script setup lang="ts">
import { AlertCircle, CircleDashed } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { computed } from 'vue'
import { RouterLink } from 'vue-router'
import ApplicantAnnouncementsCard from '../components/ApplicantAnnouncementsCard.vue'
import ApplicantLateDocsCard from '../components/ApplicantLateDocsCard.vue'
import ApplicantNotificationsCard from '../components/ApplicantNotificationsCard.vue'
import ApplicantStatusBanner from '../components/ApplicantStatusBanner.vue'
import {
  isNotFoundError,
  useMyApplicationDashboard,
} from '../composables/useMyApplication'
import { lateDocumentReminders } from '../domain/lateDocumentReminders'

const {
  applicationQuery,
  notificationsQuery,
  announcementsQuery,
  markAllRead,
  isMarkingRead,
  refetchAll,
} = useMyApplicationDashboard()

const { can } = useRoleGuard()
const isAdmin = computed(() => can('admissions.read'))

const application = computed(() => applicationQuery.data.value ?? null)
const notFound = computed(
  () =>
    applicationQuery.isError.value &&
    isNotFoundError(applicationQuery.error.value),
)
const loadFailed = computed(
  () => applicationQuery.isError.value && !notFound.value,
)

const editable = computed(
  () =>
    application.value?.status === 'DRAFT' ||
    application.value?.status === 'REVISION_NEEDED',
)

const reminders = computed(() => {
  const app = application.value
  if (!app || app.status === 'REJECTED' || editable.value) return []
  return lateDocumentReminders(app.documentTypes, app.documents)
})
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Pendaftaran Saya</CardTitle>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <template v-if="applicationQuery.isLoading.value">
          <Skeleton class="h-44 w-full shrink-0" />
          <div class="grid shrink-0 gap-4 lg:grid-cols-2">
            <Skeleton class="h-48 w-full" />
            <Skeleton class="h-48 w-full" />
          </div>
        </template>

        <Alert
          v-else-if="loadFailed"
          variant="destructive"
          class="shrink-0"
        >
          <AlertCircle class="size-4" />
          <AlertDescription class="flex items-center justify-between gap-3">
            <span>Gagal memuat data pendaftaran.</span>
            <Button
              variant="outline"
              size="sm"
              @click="refetchAll"
            >
              Coba lagi
            </Button>
          </AlertDescription>
        </Alert>

        <template v-else-if="application">
          <ApplicantStatusBanner :application="application" />
          <ApplicantLateDocsCard
            :reminders="reminders"
            class="shrink-0"
          />
          <div class="grid shrink-0 gap-4 lg:grid-cols-2">
            <ApplicantNotificationsCard
              :notifications="notificationsQuery.data.value?.data ?? []"
              :unread-count="notificationsQuery.data.value?.unreadCount ?? 0"
              :is-error="notificationsQuery.isError.value"
              :marking-read="isMarkingRead"
              @mark-all-read="markAllRead"
              @retry="refetchAll"
            />
            <ApplicantAnnouncementsCard
              :announcements="announcementsQuery.data.value ?? []"
              :is-error="announcementsQuery.isError.value"
              @retry="refetchAll"
            />
          </div>
        </template>

        <div
          v-else
          class="flex flex-1 items-center justify-center py-12"
        >
          <div class="max-w-md space-y-4 text-center">
            <CircleDashed class="mx-auto size-8 text-muted-foreground" />
            <h2 class="text-lg font-medium tracking-tight">
              Belum ada data pendaftaran
            </h2>
            <p class="text-balance text-control text-muted-foreground">
              {{
                isAdmin
                  ? 'Akun ini adalah akun admin, sehingga tidak memiliki formulir pendaftaran pribadi.'
                  : 'Akun Anda belum terhubung ke formulir pendaftaran. Hubungi panitia penerimaan untuk bantuan.'
              }}
            </p>
            <Button
              v-if="isAdmin"
              as-child
            >
              <RouterLink to="/admin/applicants">
                Buka Daftar Pendaftar
              </RouterLink>
            </Button>
          </div>
        </div>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
