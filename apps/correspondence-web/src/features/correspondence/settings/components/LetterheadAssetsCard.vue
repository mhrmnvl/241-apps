<script setup lang="ts">
import { ImageOff } from '@lucide/vue'
import { FileDropzone } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { toast } from 'vue-sonner'
import { extractFirstFile, validateImageUpload } from '@/shared/api/imageUpload'
import type { SettingAssetSlot, SettingAssetUrls } from '../types'

const props = defineProps<{
  canManage: boolean
  uploadingSlot: SettingAssetSlot | null
  assetUrls: SettingAssetUrls
}>()

const emit = defineEmits<{
  uploadAsset: [payload: { slot: SettingAssetSlot; file: File }]
}>()

const ASSET_SLOTS: readonly {
  slot: SettingAssetSlot
  title: string
  hint: string
  alt: string
}[] = [
  {
    slot: 'logo',
    title: 'Logo Kop & Watermark',
    hint: 'PNG/JPG/WebP, maks 5 MB. Dipakai pada kop surat kiri dan watermark.',
    alt: 'Logo kop madrasah',
  },
  {
    slot: 'stamp',
    title: 'Stempel Digital Madrasah',
    hint: 'PNG transparan disarankan, maks 5 MB.',
    alt: 'Stempel digital madrasah',
  },
  {
    slot: 'basmalah',
    title: 'Kaligrafi Basmalah (Opsional)',
    hint: 'PNG/JPG/WebP, maks 5 MB. Kosongkan untuk memakai teks Arab baku.',
    alt: 'Kaligrafi Basmalah',
  },
]

function handleAssetSelect(slot: SettingAssetSlot, event: Event): void {
  if (!props.canManage) return
  const file = extractFirstFile(event)
  if (!file) return
  const validationError = validateImageUpload(file)
  if (validationError) {
    toast.error(validationError)
    return
  }
  emit('uploadAsset', { slot, file })
}
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
  >
    <CardHeader standard>
      <CardTitle size="md">Aset Gambar Kop &amp; Stempel</CardTitle>
    </CardHeader>
    <CardContent variant="standard">
      <div class="grid gap-4 md:grid-cols-3">
        <div
          v-for="item in ASSET_SLOTS"
          :key="item.slot"
          class="flex flex-col gap-3 rounded-md border p-3"
          :data-testid="`setting-asset-${item.slot}`"
        >
          <div class="space-y-1">
            <p class="text-control font-medium text-foreground">
              {{ item.title }}
            </p>
            <p class="text-control text-muted-foreground">
              {{ item.hint }}
            </p>
          </div>

          <div
            class="flex h-28 items-center justify-center rounded-md border bg-muted/30 p-2"
          >
            <img
              v-if="assetUrls[item.slot]"
              :src="assetUrls[item.slot] ?? undefined"
              :alt="item.alt"
              class="max-h-full max-w-full object-contain"
            />
            <div
              v-else
              class="flex flex-col items-center gap-1 text-muted-foreground"
            >
              <ImageOff
                class="size-5"
                aria-hidden="true"
              />
              <span class="text-control">Belum ada gambar</span>
            </div>
          </div>

          <FileDropzone
            v-if="canManage"
            accept=".png,.jpg,.jpeg,.webp"
            :aria-label="`Unggah ${item.title}`"
            placeholder="Klik atau tarik gambar ke sini"
            hint="PNG, JPG, atau WebP (maks 5 MB)"
            :disabled="uploadingSlot === item.slot"
            @change="(event) => handleAssetSelect(item.slot, event)"
          />
        </div>
      </div>
    </CardContent>
  </Card>
</template>
