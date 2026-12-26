<script setup lang="ts">
import { computed } from 'vue'
import { AlertTriangle, EyeOff, Save, Send } from '@lucide/vue'
import { useRouter } from 'vue-router'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { RichTextEditor } from '@/features/post'
import { usePageForm } from '../composables/usePageForm'
import { PUBLISH_STATUS_LABELS } from '@/shared/publishStatus'

const router = useRouter()
const { can } = useRoleGuard()
const canPublish = computed(() => can('portal-pages.publish'))
const {
  isEdit,
  version,
  status,
  slugChanged,
  conflictDetected,
  detailQuery,
  values,
  setFieldValue,
  busy,
  persist,
  togglePublished,
} = usePageForm()
</script>

<template>
  <PageCard
    :title="isEdit ? 'Ubah Halaman' : 'Halaman Baru'"
    :subtitle="isEdit ? `Versi ${version}` : undefined"
    back-label="Kembali ke daftar halaman"
    @back="void router.push({ name: 'admin-pages' })"
  >
    <template #badge>
      <Badge
        v-if="isEdit"
        variant="secondary"
      >
        {{ PUBLISH_STATUS_LABELS[status] }}
      </Badge>
    </template>
    <ServiceUnavailable
      v-if="detailQuery.isLoadingError.value"
      subject="Halaman"
      message="Terjadi gangguan saat mengambil isi halaman."
      :retry="() => void detailQuery.refetch()"
      :is-retrying="detailQuery.isFetching.value"
    />
    <div
      v-else
      class="mx-auto w-full max-w-4xl space-y-4"
    >
      <Alert
        v-if="conflictDetected"
        variant="destructive"
        role="alert"
      >
        <AlertTriangle class="size-4" />
        <AlertTitle>Halaman berubah di tempat lain</AlertTitle>
        <AlertDescription class="flex items-center justify-between gap-2">
          <span>Muat ulang untuk melihat perubahan terbaru.</span>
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
      <FloatingField
        v-slot="{ componentField }"
        name="title"
        label="Judul"
        required
      >
        <FormControl>
          <Input
            v-bind="componentField"
            name="title"
            placeholder="mis. Visi & Misi"
          />
        </FormControl>
      </FloatingField>
      <div
        v-if="isEdit"
        class="space-y-1.5"
      >
        <FloatingField
          v-slot="{ componentField }"
          name="slug"
          label="Alamat halaman (/slug)"
        >
          <FormControl>
            <Input
              v-bind="componentField"
              name="slug"
            />
          </FormControl>
        </FloatingField>
        <p
          v-if="slugChanged"
          class="text-xs text-muted-foreground"
        >
          Alamat lama akan tetap mengarah ke sini, tetapi tautan yang sudah
          dicetak sebaiknya diperbarui.
        </p>
      </div>
      <div class="space-y-1.5">
        <Label>Isi Halaman</Label>
        <RichTextEditor
          :model-value="values.body ?? ''"
          @update:model-value="setFieldValue('body', $event)"
        />
      </div>
      <details class="rounded-md border p-4">
        <summary class="cursor-pointer text-sm font-medium">
          Pengaturan pencarian &amp; berbagi
        </summary>
        <div class="mt-4 space-y-4">
          <FloatingField
            v-slot="{ componentField }"
            name="metaTitle"
            label="Judul di hasil pencarian"
          >
            <FormControl>
              <Input
                v-bind="componentField"
                name="metaTitle"
                :placeholder="values.title || 'Mengikuti judul halaman'"
              />
            </FormControl>
          </FloatingField>
          <FloatingField
            v-slot="{ componentField }"
            name="metaDescription"
            label="Deskripsi di hasil pencarian"
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                name="metaDescription"
                rows="2"
                placeholder="Kosongkan untuk mengambil awal isi halaman"
              />
            </FormControl>
          </FloatingField>
        </div>
      </details>
    </div>
    <template
      v-if="!detailQuery.isLoadingError.value"
      #footer
    >
      <Button
        type="button"
        variant="outline"
        :disabled="busy"
        @click="void persist()"
      >
        <Save class="size-4" /> Simpan
      </Button>
      <Button
        v-if="canPublish"
        type="button"
        :disabled="busy"
        @click="void togglePublished()"
      >
        <component
          :is="status === 'PUBLISHED' ? EyeOff : Send"
          class="size-4"
        />
        {{ status === 'PUBLISHED' ? 'Tarik dari publikasi' : 'Terbitkan' }}
      </Button>
    </template>
  </PageCard>
</template>
