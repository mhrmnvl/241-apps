<script setup lang="ts">
import { computed } from 'vue'
import { AlertTriangle, EyeOff, Save, Send } from '@lucide/vue'
import { useRouter } from 'vue-router'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { BackButton } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'
import { Separator } from '@mts241alikhlash/ui/separator'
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
  <div class="mx-auto w-full max-w-4xl space-y-4">
    <Card gap="none">
      <CardHeader standard>
        <div class="flex items-start gap-3">
          <BackButton
            label="Kembali ke daftar halaman"
            @click="void router.push({ name: 'admin-pages' })"
          />
          <div>
            <CardTitle size="lg">
              {{ isEdit ? 'Ubah Halaman' : 'Halaman Baru' }}
            </CardTitle>
            <CardDescription v-if="isEdit">Versi {{ version }}</CardDescription>
          </div>
        </div>
        <Badge
          v-if="isEdit"
          variant="secondary"
        >
          {{ PUBLISH_STATUS_LABELS[status] }}
        </Badge>
      </CardHeader>

      <CardContent class="space-y-4 px-4 py-4">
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

        <Separator />

        <div class="flex flex-wrap items-center gap-3">
          <Button
            type="button"
            variant="outline"
            :disabled="busy"
            @click="void persist()"
          >
            <Save class="size-4" />
            Simpan
          </Button>
          <Button
            v-if="canPublish"
            type="button"
            class="ml-auto"
            :disabled="busy"
            @click="void togglePublished()"
          >
            <component
              :is="status === 'PUBLISHED' ? EyeOff : Send"
              class="size-4"
            />
            {{ status === 'PUBLISHED' ? 'Tarik dari publikasi' : 'Terbitkan' }}
          </Button>
        </div>
      </CardContent>
    </Card>
  </div>
</template>
