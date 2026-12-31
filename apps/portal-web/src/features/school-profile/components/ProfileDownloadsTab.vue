<script setup lang="ts">
import { computed, ref } from 'vue'
import { Paperclip, Plus } from '@lucide/vue'
import { toast } from 'vue-sonner'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingField, FormControl, FormField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { MediaLibraryDialog, type MediaSelection } from '@/features/media'
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import { useDownloadFiles } from '../composables/useDownloadFiles'
import { MAX_LIST_ITEMS } from '../schemas/profileListSchemas'
import type { SchoolProfileFormValues } from '../types'
import ProfileExampleButton from './ProfileExampleButton.vue'
import ProfileRowActions from './ProfileRowActions.vue'

const props = defineProps<{
  values: SchoolProfileFormValues
  disabled: boolean
  helpers: ProfileArrayHelpers
}>()

const downloads = computed(() => props.values.downloads)

const { canPick, permissionNote, rememberName, describeFile } =
  useDownloadFiles(() => downloads.value.some((item) => item.fileId !== null))

const pickerOpen = ref(false)
const pickingIndex = ref(0)
const replaces = computed(() =>
  downloads.value.length > 0 ? `${downloads.value.length} unduhan` : null,
)

function openPicker(index: number) {
  pickingIndex.value = index
  pickerOpen.value = true
}

function onSelect(selection: MediaSelection) {
  if (selection.mimeType !== 'application/pdf') {
    toast.error('Unduhan harus berupa berkas PDF. Pilih berkas lain.')
    return
  }
  rememberName(selection)
  props.helpers.setDownloadFile(pickingIndex.value, selection.fileId)
}
</script>

<template>
  <div class="space-y-3">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div>
        <p class="text-control font-medium">
          Unduhan ({{ downloads.length }} dari maks. {{ MAX_LIST_ITEMS }})
        </p>
        <p class="text-xs text-muted-foreground">
          Berkas PDF yang bisa diunduh pengunjung, paling besar 5 MB.
        </p>
      </div>
      <div class="flex flex-wrap gap-2">
        <ProfileExampleButton
          :replaces="replaces"
          :disabled="disabled"
          @fill="helpers.fillDownloads"
        />
        <Button
          type="button"
          variant="outline"
          :disabled="disabled || downloads.length >= MAX_LIST_ITEMS"
          @click="helpers.addDownload"
        >
          <Plus
            class="size-4"
            aria-hidden="true"
          />
          Tambah unduhan
        </Button>
      </div>
    </div>

    <Alert
      v-if="permissionNote"
      variant="info"
    >
      <AlertDescription>{{ permissionNote }}</AlertDescription>
    </Alert>

    <p
      v-if="downloads.length === 0"
      class="rounded-md border border-dashed p-4 text-center text-xs text-muted-foreground"
    >
      Belum ada unduhan.
    </p>

    <Card
      v-for="(item, index) in downloads"
      :key="index"
      gap="none"
    >
      <CardHeader standard>
        <CardTitle size="md">
          Unduhan {{ index + 1 }}: {{ item.title || 'Belum diisi' }}
        </CardTitle>
        <ProfileRowActions
          :label="`unduhan ${index + 1}`"
          :is-first="index === 0"
          :is-last="index === downloads.length - 1"
          :disabled="disabled"
          @move="helpers.moveDownload(index, index + $event)"
          @remove="helpers.removeDownload(index)"
        />
      </CardHeader>
      <CardContent
        variant="standard"
        class="space-y-3"
      >
        <FloatingField
          v-slot="{ componentField }"
          :name="`downloads[${index}].title`"
          label="Judul"
          required
        >
          <FormControl>
            <Input
              v-bind="componentField"
              maxlength="100"
              :disabled="disabled"
            />
          </FormControl>
        </FloatingField>
        <FloatingField
          v-slot="{ componentField }"
          :name="`downloads[${index}].description`"
          label="Keterangan"
        >
          <FormControl>
            <Input
              v-bind="componentField"
              maxlength="200"
              :disabled="disabled"
            />
          </FormControl>
        </FloatingField>
        <FormField
          v-slot="{ errorMessage }"
          :name="`downloads[${index}].fileId`"
        >
          <div class="flex flex-wrap items-center gap-2">
            <Button
              type="button"
              variant="outline"
              :aria-label="`${item.fileId ? 'Ganti' : 'Pilih'} berkas unduhan ${index + 1}`"
              :disabled="disabled || !canPick"
              @click="openPicker(index)"
            >
              <Paperclip
                class="size-4"
                aria-hidden="true"
              />
              {{ item.fileId ? 'Ganti berkas' : 'Pilih berkas' }}
            </Button>
            <span class="min-w-0 text-xs break-words text-muted-foreground">
              {{ describeFile(item.fileId) }}
            </span>
          </div>
          <p
            v-if="errorMessage"
            role="alert"
            class="text-xs text-destructive"
          >
            {{ errorMessage }}
          </p>
        </FormField>
      </CardContent>
    </Card>

    <MediaLibraryDialog
      v-model:open="pickerOpen"
      :require-alt-text="false"
      allow-pdf
      @select="onSelect"
    />
  </div>
</template>
