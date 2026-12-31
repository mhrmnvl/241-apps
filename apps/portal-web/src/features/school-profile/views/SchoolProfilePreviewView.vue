<script setup lang="ts">
import { computed, watch } from 'vue'
import { useRouter } from 'vue-router'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Button } from '@mts241alikhlash/ui/button'
import { HomeView, SchoolPage } from '@/features/homepage'
import {
  LandingFooter,
  LandingHeader,
  type PublicSchoolProfile,
} from '@/features/landing'
import { SCHOOL_PAGES } from '@/features/landing/data/landingSections'
import '@/features/landing/styles/landing.css'
import { usePublicNavigationQuery } from '@/features/page'
import {
  queryEnum,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { useProfileMediaUrls } from '../composables/useProfileMediaUrls'
import {
  activeEditorial,
  useSchoolProfileAdminQuery,
  useSchoolProfileMutations,
} from '../composables/useSchoolProfileAdmin'

const PAGES = [{ id: 'home', label: 'Beranda' }, ...SCHOOL_PAGES] as const

const router = useRouter()
const page = useQueryState(
  'page',
  queryEnum(
    PAGES.map(({ id }) => id),
    'home',
  ),
)
const { can } = useRoleGuard()
const canUpdate = computed(() => can('portal-settings.update'))

const navQuery = usePublicNavigationQuery()
const profileQuery = useSchoolProfileAdminQuery()
const { publishMutation } = useSchoolProfileMutations()
const { mediaUrls, ensureMany } = useProfileMediaUrls()

const profileState = computed(() => profileQuery.data.value ?? null)
const publicNav = computed(() => navQuery.data.value ?? [])

const previewProfile = computed<PublicSchoolProfile | null>(() => {
  const state = profileState.value
  if (!state) return null
  return {
    editorial: activeEditorial(state),
    identity: state.liveSnapshot.identity ?? null,
    academic: state.liveSnapshot.academic ?? null,
    employee: state.liveSnapshot.employee ?? null,
    student: state.liveSnapshot.student ?? null,
    syncedAt: state.liveSnapshot.syncedAt,
  }
})

watch(
  [previewProfile, page],
  ([profile, openPage]) => {
    if (!profile) return
    const fileIds = [
      ...profile.editorial.hero.slides.map((slide) => slide.fileId),
      profile.editorial.about.principalPhotoFileId,
      ...(openPage === 'services'
        ? (profile.editorial.downloads ?? []).map(({ fileId }) => fileId)
        : []),
    ]
    void ensureMany(fileIds)
  },
  { immediate: true },
)

const loadError = computed(() =>
  profileQuery.isError.value
    ? readServiceError(
        profileQuery.error.value,
        'Gagal memuat pratinjau profil madrasah.',
      )
    : null,
)

const bannerState = computed(() => {
  const state = profileState.value
  if (!state) {
    return {
      label: 'Pratinjau profil madrasah',
      borderClass: 'border-border',
      textClass: 'font-medium text-muted-foreground',
    }
  }
  if (state.hasUnpublishedChanges) {
    return {
      label: 'Pratinjau draf: belum terbit',
      borderClass: 'border-warning/30',
      textClass: 'font-semibold text-warning',
    }
  }
  if (state.publishedAt) {
    return {
      label: 'Menampilkan profil yang sudah terbit',
      borderClass: 'border-success/30',
      textClass: 'font-semibold text-success',
    }
  }
  return {
    label: 'Menampilkan isi bawaan',
    borderClass: 'border-border',
    textClass: 'font-medium text-muted-foreground',
  }
})

function publishDraft() {
  const seen = profileState.value
  if (!canUpdate.value || !seen?.hasUnpublishedChanges) return
  publishMutation.mutate(seen)
}
</script>

<template>
  <div class="landing-page-shell flex min-h-svh flex-col">
    <div
      data-test="preview-banner"
      role="status"
      :class="[
        'sticky top-0 z-50 flex flex-wrap items-center justify-between gap-2 border-b bg-card px-4 py-3 text-control shadow-sm',
        bannerState.borderClass,
      ]"
    >
      <span :class="bannerState.textClass">{{ bannerState.label }}</span>
      <div class="flex flex-wrap items-center gap-2">
        <Button
          type="button"
          variant="outline"
          @click="router.push('/admin/profile')"
        >
          Kembali ke Pengaturan
        </Button>
        <Button
          v-if="canUpdate"
          type="button"
          :disabled="
            publishMutation.isPending.value ||
            !profileState?.hasUnpublishedChanges
          "
          @click="publishDraft"
        >
          {{ publishMutation.isPending.value ? 'Menerbitkan…' : 'Terbitkan' }}
        </Button>
      </div>
      <div
        role="group"
        aria-label="Halaman pratinjau"
        class="flex w-full gap-2 overflow-x-auto p-1"
      >
        <Button
          v-for="{ id, label } in PAGES"
          :key="id"
          type="button"
          variant="outline"
          class="shrink-0"
          :aria-pressed="id === page"
          @click="page = id"
        >
          {{ label }}
        </Button>
      </div>
    </div>

    <div
      v-if="profileQuery.isPending.value"
      role="status"
      class="mx-auto w-full max-w-xl p-6 text-center text-control text-muted-foreground"
    >
      Memuat pratinjau profil madrasah…
    </div>

    <div
      v-else-if="loadError"
      role="alert"
      class="mx-auto my-6 w-full max-w-xl space-y-3 rounded-lg border bg-card p-4 text-center"
    >
      <p class="text-control text-destructive">{{ loadError }}</p>
      <Button
        type="button"
        variant="outline"
        @click="profileQuery.refetch()"
      >
        Coba lagi
      </Button>
    </div>

    <template v-else-if="previewProfile">
      <div class="preview-canvas flex flex-1 flex-col">
        <LandingHeader
          :nav-items="publicNav"
          :profile="previewProfile"
        />

        <main
          id="main-content"
          class="flex-1"
        >
          <SchoolPage
            v-if="page !== 'home'"
            :page="page"
            :profile="previewProfile"
            :media-urls="mediaUrls"
            @retry="profileQuery.refetch()"
          />
          <HomeView
            v-else
            mode="draft"
            :draft-override="previewProfile"
            :media-urls="mediaUrls"
          />
        </main>

        <LandingFooter
          :nav-items="publicNav"
          :identity="previewProfile.identity ?? null"
        />
      </div>
    </template>
  </div>
</template>
