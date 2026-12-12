<script setup lang="ts">
import { CircleDashed } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
import { Card, CardContent } from '@mts241alikhlash/ui/card'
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
  <div
    v-if="applicationQuery.isLoading.value"
    class="space-y-4 p-4 sm:p-6"
  >
    <Skeleton class="h-44 w-full" />
    <div class="grid gap-4 lg:grid-cols-2">
      <Skeleton class="h-48 w-full" />
      <Skeleton class="h-48 w-full" />
    </div>
  </div>

  <div
    v-else-if="loadFailed"
    class="flex min-h-[60vh] items-center justify-center p-6"
  >
    <Card class="w-full max-w-md text-center">
      <CardContent class="space-y-4 p-4">
        <p class="text-control text-destructive">
          Gagal memuat data pendaftaran.
        </p>
        <Button
          variant="outline"
          @click="refetchAll"
        >
          Coba lagi
        </Button>
      </CardContent>
    </Card>
  </div>

  <div
    v-else-if="application"
    class="space-y-4 p-4 sm:p-6"
  >
    <ApplicantStatusBanner :application="application" />
    <ApplicantLateDocsCard :reminders="reminders" />

    <div class="grid gap-4 lg:grid-cols-2">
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
  </div>

  <div
    v-else
    class="flex min-h-[60vh] items-center justify-center p-6"
  >
    <Card class="w-full max-w-md text-center">
      <CardContent class="space-y-4 p-4">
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
          <RouterLink to="/admin/applicants">Buka Daftar Pendaftar</RouterLink>
        </Button>
      </CardContent>
    </Card>
  </div>
</template>
