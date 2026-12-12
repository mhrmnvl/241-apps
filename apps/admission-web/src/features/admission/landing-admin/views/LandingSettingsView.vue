<script setup lang="ts">
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { Tabs, TabsList, TabsTrigger } from '@mts241alikhlash/ui/tabs'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import {
  queryEnum,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { computed, reactive, ref } from 'vue'
import { onBeforeRouteLeave, useRouter } from 'vue-router'
import { extractAdmissionError } from '@/shared/error'
import { formatDate } from '@/shared/format'
import { LANDING_DEFAULTS } from '../../landing/data/landingDefaults'
import { LANDING_SECTION_KEYS } from '../../landing/types'
import type { LandingContent, LandingSectionKey } from '../../landing/types'
import LandingConfirmDialog from '../components/LandingConfirmDialog.vue'
import LandingSectionForm from '../components/LandingSectionForm.vue'
import { useLandingAdmin } from '../composables/useLandingAdmin'
import { LANDING_SECTIONS } from '../data/landingFormSections'

useBreadcrumbs(() => [
  { title: 'Admin PSB', href: '/admin' },
  { title: 'Halaman Depan', href: '/admin/landing' },
])

const router = useRouter()
const { can } = useRoleGuard()
const canUpdate = computed(() => can('admission-landing.update'))
const canPublish = computed(() => can('admission-landing.publish'))

const {
  draftQuery,
  saveSection,
  isSaving,
  publish,
  isPublishing,
  discard,
  isDiscarding,
} = useLandingAdmin()

const activeSection = useQueryState<LandingSectionKey>(
  'section',
  queryEnum(LANDING_SECTION_KEYS, 'hero'),
)
const dirtyKeys = reactive(new Set<LandingSectionKey>())
const formsVersion = ref(0)
const confirmOpen = ref(false)
const confirmAction = ref<'publish' | 'discard'>('publish')

const overview = computed(() => draftQuery.data.value ?? null)
const busy = computed(
  () => isSaving.value || isPublishing.value || isDiscarding.value,
)
const loadError = computed(() =>
  draftQuery.isError.value
    ? extractAdmissionError(
        draftQuery.error.value,
        'Gagal memuat pengaturan halaman depan.',
      )
    : null,
)
const publishedLabel = computed(() =>
  overview.value?.publishedAt
    ? `Terakhir terbit ${formatDate(overview.value.publishedAt)}`
    : 'Belum pernah diterbitkan',
)

function sectionContent(
  key: LandingSectionKey,
): LandingContent[LandingSectionKey] {
  return overview.value?.sections[key] ?? LANDING_DEFAULTS[key]
}

function onDirty(key: LandingSectionKey, dirty: boolean): void {
  if (dirty) dirtyKeys.add(key)
  else dirtyKeys.delete(key)
}

async function onSave(
  key: LandingSectionKey,
  content: LandingContent[LandingSectionKey],
): Promise<void> {
  await saveSection({ key, content })
  dirtyKeys.delete(key)
}

function askConfirm(action: 'publish' | 'discard'): void {
  confirmAction.value = action
  confirmOpen.value = true
}

async function runConfirm(): Promise<void> {
  if (confirmAction.value === 'publish') {
    await publish()
  } else {
    await discard()
    dirtyKeys.clear()
    formsVersion.value += 1
  }
  confirmOpen.value = false
}

onBeforeRouteLeave(() => {
  if (dirtyKeys.size === 0) return true
  return window.confirm(
    'Ada perubahan yang belum disimpan. Tinggalkan halaman ini?',
  )
})
</script>

<template>
  <div class="space-y-4 p-4 sm:p-6">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-xl font-semibold">Pengaturan Halaman Depan</h1>
        <p class="text-sm text-muted-foreground">
          Ubah teks dan gambar halaman depan PPDB sebelum diterbitkan ke publik.
        </p>
      </div>
      <Button
        variant="outline"
        @click="router.push('/admin/landing/preview')"
      >
        Pratinjau
      </Button>
    </div>

    <div
      v-if="loadError"
      role="alert"
      class="space-y-3 rounded-md border border-destructive/30 bg-destructive/5 p-4"
    >
      <p class="text-sm text-destructive">{{ loadError }}</p>
      <Button
        variant="outline"
        size="sm"
        @click="draftQuery.refetch()"
      >
        Coba lagi
      </Button>
    </div>

    <template v-else-if="overview">
      <div
        data-test="landing-status"
        class="flex flex-wrap items-center justify-between gap-3 rounded-lg border bg-muted/20 p-4"
      >
        <div class="space-y-1">
          <Badge
            :variant="overview.hasUnpublishedChanges ? 'default' : 'secondary'"
          >
            {{
              overview.hasUnpublishedChanges
                ? 'Ada perubahan belum diterbitkan'
                : overview.publishedAt
                  ? 'Sudah terbit'
                  : 'Isi bawaan'
            }}
          </Badge>
          <p class="text-xs text-muted-foreground">{{ publishedLabel }}</p>
        </div>

        <div class="flex flex-wrap gap-2">
          <Button
            v-if="canUpdate"
            variant="outline"
            :disabled="!overview.hasUnpublishedChanges || busy"
            @click="askConfirm('discard')"
          >
            Buang perubahan
          </Button>
          <Button
            v-if="canPublish"
            :disabled="!overview.hasUnpublishedChanges || busy"
            @click="askConfirm('publish')"
          >
            Terbitkan
          </Button>
        </div>
      </div>

      <Tabs
        :model-value="activeSection"
        @update:model-value="activeSection = $event as LandingSectionKey"
      >
        <TabsList class="flex-wrap">
          <TabsTrigger
            v-for="section in LANDING_SECTIONS"
            :key="section.key"
            :value="section.key"
          >
            {{ section.label }}
            <span
              v-if="dirtyKeys.has(section.key)"
              class="ml-1 text-xs"
            >
              *
            </span>
          </TabsTrigger>
        </TabsList>
      </Tabs>

      <LandingSectionForm
        v-for="section in LANDING_SECTIONS"
        v-show="activeSection === section.key"
        :key="`${section.key}-${formsVersion}`"
        :config="section"
        :initial="sectionContent(section.key)"
        :saving="isSaving"
        :disabled="!canUpdate"
        @save="onSave(section.key, $event)"
        @dirty="onDirty(section.key, $event)"
      />
    </template>

    <LandingConfirmDialog
      v-model:open="confirmOpen"
      :action="confirmAction"
      :busy="busy"
      @confirm="runConfirm"
    />
  </div>
</template>
