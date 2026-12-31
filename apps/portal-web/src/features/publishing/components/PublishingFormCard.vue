<script setup lang="ts">
import { computed } from 'vue'
import { AlertTriangle } from '@lucide/vue'
import { useRouter } from 'vue-router'
import { UnsavedChangesDialog } from '@mts241alikhlash/platform/layout'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import type { PublishingFormState } from '../types'

const props = defineProps<{ state: PublishingFormState }>()

const router = useRouter()
const {
  feature,
  isUnavailable,
  isDirty,
  hasConflict,
  isEdit,
  isBusy,
  status,
  canPublish,
  save,
  unpublish,
  reload,
} = props.state
const itemLabel = feature.noun.toLowerCase()
const isOut = computed(
  () => status.value === 'PUBLISHED' || status.value === 'SCHEDULED',
)
</script>

<template>
  <PageCard
    :title="isEdit ? `Ubah ${feature.noun}` : `${feature.noun} Baru`"
    :back-label="`Kembali ke daftar ${itemLabel}`"
    @back="void router.push({ name: feature.listRoute })"
  >
    <ServiceUnavailable
      v-if="isUnavailable"
      :subject="feature.noun"
      :message="`Terjadi gangguan saat mengambil isi ${itemLabel}.`"
      :retry="() => void reload()"
      :is-retrying="isBusy"
    />
    <div
      v-else
      class="mx-auto w-full max-w-4xl space-y-4"
    >
      <Alert
        v-if="hasConflict"
        variant="destructive"
        role="alert"
      >
        <AlertTriangle aria-hidden="true" />
        <AlertTitle>Konflik pembaruan</AlertTitle>
        <AlertDescription class="flex items-center justify-between gap-2">
          <span>
            {{ feature.noun }} ini baru saja diubah pengguna lain. Memuat ulang
            membuang perubahan Anda di halaman ini.
          </span>
          <Button
            type="button"
            variant="outline"
            size="sm"
            @click="void reload()"
          >
            Muat ulang
          </Button>
        </AlertDescription>
      </Alert>
      <slot />
    </div>
    <template
      v-if="!isUnavailable"
      #footer
    >
      <Button
        v-if="canPublish && isOut"
        type="button"
        variant="outline"
        :disabled="isBusy"
        @click="void unpublish()"
      >
        Tarik ke draf
      </Button>
      <Button
        type="button"
        :variant="canPublish && !isOut ? 'outline' : 'default'"
        :disabled="isBusy"
        @click="void save()"
      >
        Simpan
      </Button>
      <Button
        v-if="canPublish && !isOut"
        type="button"
        :disabled="isBusy"
        @click="void save(true)"
      >
        Terbitkan
      </Button>
      <UnsavedChangesDialog :has-changes="isDirty" />
    </template>
  </PageCard>
</template>
