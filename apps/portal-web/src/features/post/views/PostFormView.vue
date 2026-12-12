<script setup lang="ts">
import { computed } from 'vue'
import { AlertTriangle } from '@lucide/vue'
import { useRouter } from 'vue-router'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  useCategoriesQuery,
  usePublicCategoriesQuery,
} from '@/features/taxonomy'
import PostFormActionsBar from '../components/PostFormActionsBar.vue'
import PostFormAnnouncementFields from '../components/PostFormAnnouncementFields.vue'
import PostFormFields from '../components/PostFormFields.vue'
import PostFormSeoPreview from '../components/PostFormSeoPreview.vue'
import { usePostForm } from '../composables/usePostForm'
import {
  POST_MISSING_FIELD_LABELS,
  POST_TYPE_ADMIN_ROUTES,
  POST_TYPE_LABELS,
} from '../types'

const router = useRouter()
const { can } = useRoleGuard()
const canReadAdminCategories = computed(() => can('portal-categories.read'))
const canPublish = computed(() => can('portal-posts.publish'))
const categoriesQuery = useCategoriesQuery(canReadAdminCategories)
const publicCategoriesQuery = usePublicCategoriesQuery(
  computed(() => !canReadAdminCategories.value),
)
const activeCategories = computed(() => {
  const source = canReadAdminCategories.value
    ? (categoriesQuery.data.value ?? [])
    : (publicCategoriesQuery.data.value ?? [])
  return source.filter((cat) => cat.isActive)
})

const {
  isEdit,
  postType,
  status,
  coverImageUrl,
  scheduleEnabled,
  scheduledAt,
  missingFields,
  conflictDetected,
  detailQuery,
  values,
  setFieldValue,
  saving,
  publishing,
  busy,
  persistDraft,
  handlePublish,
  handleLifecycle,
} = usePostForm()
</script>

<template>
  <div class="mx-auto w-full max-w-4xl space-y-4">
    <div class="flex items-center gap-3">
      <BackButton
        label="Kembali"
        @click="void router.push(POST_TYPE_ADMIN_ROUTES[postType])"
      />
      <h1 class="text-xl font-semibold">
        {{ isEdit ? 'Ubah' : 'Tulis' }} {{ POST_TYPE_LABELS[postType] }}
      </h1>
    </div>

    <Alert
      v-if="conflictDetected"
      variant="destructive"
      role="alert"
    >
      <AlertTriangle class="size-4" />
      <AlertTitle>Konflik pembaruan</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>
          Konten ini baru saja diubah pengguna lain. Muat ulang versi terbaru.
        </span>
        <Button
          type="button"
          variant="outline"
          size="sm"
          @click="() => void detailQuery.refetch()"
        >
          Muat ulang
        </Button>
      </AlertDescription>
    </Alert>

    <Alert
      v-if="missingFields.length > 0"
      variant="destructive"
      role="alert"
    >
      <AlertTriangle class="size-4" />
      <AlertTitle>Belum bisa diterbitkan</AlertTitle>
      <AlertDescription>
        Lengkapi dulu:
        {{
          missingFields
            .map((field) => POST_MISSING_FIELD_LABELS[field] ?? field)
            .join(', ')
        }}.
      </AlertDescription>
    </Alert>

    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Detail Konten</CardTitle>
      </CardHeader>
      <CardContent class="space-y-4 px-4 py-4">
        <PostFormFields
          :active-categories="activeCategories"
          :cover-file-id="values.coverFileId ?? null"
          :cover-alt-text="values.coverAltText ?? ''"
          :cover-image-url="coverImageUrl"
          :is-published="status === 'PUBLISHED'"
          :body="values.body ?? ''"
          @update:category-id="setFieldValue('categoryId', $event)"
          @update:cover-file-id="setFieldValue('coverFileId', $event)"
          @update:cover-alt-text="setFieldValue('coverAltText', $event)"
          @update:body="setFieldValue('body', $event)"
        />

        <PostFormAnnouncementFields
          v-if="postType === 'PENGUMUMAN'"
          :expires-at="values.expiresAt ?? ''"
          :attachment-file-id="values.attachmentFileId ?? null"
          @update:expires-at="setFieldValue('expiresAt', $event)"
          @update:attachment-file-id="setFieldValue('attachmentFileId', $event)"
        />

        <PostFormSeoPreview
          :title="values.title ?? ''"
          :summary="values.summary ?? ''"
          :meta-title="values.metaTitle ?? ''"
          :meta-description="values.metaDescription ?? ''"
          :cover-file-id="values.coverFileId ?? null"
          :is-published="status === 'PUBLISHED'"
        />

        <PostFormActionsBar
          v-model:schedule-enabled="scheduleEnabled"
          v-model:scheduled-at="scheduledAt"
          :is-edit="isEdit"
          :status="status"
          :can-publish="canPublish"
          :saving="saving"
          :publishing="publishing"
          :busy="busy"
          @save-draft="void persistDraft()"
          @publish="void handlePublish()"
          @unpublish="void handleLifecycle('unpublish')"
          @archive="void handleLifecycle('archive')"
        />
      </CardContent>
    </Card>
  </div>
</template>
