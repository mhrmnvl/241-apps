<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { Tabs, TabsList, TabsTrigger } from '@mts241alikhlash/ui/tabs'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import {
  queryEnum,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { computed, reactive, ref } from 'vue'
import { onBeforeRouteLeave, useRouter } from 'vue-router'
import { LANDING_DEFAULTS } from '../../landing/data/landingDefaults'
import { LANDING_SECTION_KEYS } from '../../landing/types'
import type { LandingContent, LandingSectionKey } from '../../landing/types'
import AdmissionLoadError from '../../shared/components/AdmissionLoadError.vue'
import LandingConfirmDialog from '../components/LandingConfirmDialog.vue'
import LandingSectionForm from '../components/LandingSectionForm.vue'
import { useLandingAdmin } from '../composables/useLandingAdmin'
import { LANDING_SECTIONS } from '../data/landingFormSections'

useBreadcrumbs(() => [
  { title: 'Admin PPDB', href: '/admin' },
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
    ? readServiceError(
        draftQuery.error.value,
        'Gagal memuat pengaturan halaman depan.',
      )
    : null,
)
const publishedLabel = computed(() =>
  overview.value?.publishedAt
    ? `Terakhir terbit ${formatDate(overview.value.publishedAt, 'long')}`
    : 'Belum pernah diterbitkan',
)

const sectionContent = (key: LandingSectionKey) =>
  overview.value?.sections[key] ?? LANDING_DEFAULTS[key]
const onDirty = (key: LandingSectionKey, dirty: boolean) =>
  dirty ? dirtyKeys.add(key) : dirtyKeys.delete(key)
async function onSave(
  key: LandingSectionKey,
  content: LandingContent[LandingSectionKey],
): Promise<void> {
  await saveSection({ key, content })
  dirtyKeys.delete(key)
}
const askConfirm = (action: 'publish' | 'discard') => {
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
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Pengaturan Halaman Depan</CardTitle>
        <Button
          variant="outline"
          class="shrink-0"
          @click="router.push('/admin/landing/preview')"
        >
          Pratinjau
        </Button>
      </CardHeader>
      <CardContent
        variant="standard"
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto"
      >
        <AdmissionLoadError
          v-if="loadError"
          :message="loadError"
          @retry="draftQuery.refetch()"
        />

        <template v-else-if="overview">
          <Card
            gap="none"
            data-test="landing-status"
            class="shrink-0"
          >
            <CardHeader standard>
              <CardTitle size="md">Status Publikasi</CardTitle>
              <div class="flex flex-wrap gap-2">
                <Button
                  v-if="canUpdate"
                  variant="outline"
                  size="sm"
                  :disabled="!overview.hasUnpublishedChanges || busy"
                  @click="askConfirm('discard')"
                >
                  Buang perubahan
                </Button>
                <Button
                  v-if="canPublish"
                  size="sm"
                  :disabled="!overview.hasUnpublishedChanges || busy"
                  @click="askConfirm('publish')"
                >
                  Terbitkan
                </Button>
              </div>
            </CardHeader>
            <CardContent
              variant="standard"
              class="flex flex-wrap items-center justify-between gap-2"
            >
              <Badge
                :variant="
                  overview.hasUnpublishedChanges ? 'default' : 'secondary'
                "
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
            </CardContent>
          </Card>

          <Tabs
            class="shrink-0"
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
      </CardContent>
      <CardFooter plain />
    </Card>

    <LandingConfirmDialog
      v-model:open="confirmOpen"
      :action="confirmAction"
      :busy="busy"
      @confirm="runConfirm"
    />
  </div>
</template>
