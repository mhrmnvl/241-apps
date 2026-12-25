<script setup lang="ts">
import { ref } from 'vue'
import { Camera, Loader2, Trash2 } from '@lucide/vue'
import { Avatar, AvatarFallback, AvatarImage } from '@mts241alikhlash/ui/avatar'
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '@mts241alikhlash/ui/tooltip'
import { compressImage } from '@mts241alikhlash/web-shared/utils/compress-image'

defineProps<{
  name: string
  initials: string
  url?: string | null
  editable: boolean
  uploading: boolean
}>()

const emit = defineEmits<{ pick: [file: File]; remove: [] }>()

const photoInput = ref<HTMLInputElement | null>(null)

async function onPhotoPicked(event: Event) {
  const input = event.target as HTMLInputElement
  const picked = input.files?.[0]
  input.value = ''
  const file = picked && (await compressImage(picked))
  if (file) emit('pick', file)
}
</script>

<template>
  <div class="relative shrink-0 mb-4">
    <Avatar class="size-24 border-2 border-primary/20">
      <AvatarImage
        v-if="url"
        :src="url"
        :alt="name"
      />
      <AvatarFallback class="bg-primary/10 text-2xl font-semibold text-primary">
        {{ initials }}
      </AvatarFallback>
    </Avatar>

    <template v-if="editable">
      <input
        ref="photoInput"
        type="file"
        accept="image/jpeg,image/png,image/webp,image/avif"
        class="hidden"
        @change="onPhotoPicked"
      />
      <TooltipProvider :delay-duration="300">
        <Tooltip>
          <TooltipTrigger as-child>
            <button
              type="button"
              :aria-label="url ? 'Ganti foto' : 'Unggah foto'"
              :disabled="uploading"
              class="absolute -bottom-1 -right-1 flex size-8 items-center justify-center rounded-full border-2 border-background bg-primary text-primary-foreground shadow-sm transition-opacity hover:opacity-90 disabled:opacity-50 cursor-pointer"
              @click="photoInput?.click()"
            >
              <Loader2
                v-if="uploading"
                class="size-4 animate-spin"
              />
              <Camera
                v-else
                class="size-4"
              />
            </button>
          </TooltipTrigger>
          <TooltipContent side="bottom">
            {{ url ? 'Ganti foto' : 'Unggah foto' }}
          </TooltipContent>
        </Tooltip>
        <Tooltip v-if="url && !uploading">
          <TooltipTrigger as-child>
            <button
              type="button"
              aria-label="Hapus foto"
              class="absolute -bottom-1 -left-1 flex size-8 items-center justify-center rounded-full border-2 border-background bg-destructive text-destructive-foreground shadow-sm transition-opacity hover:opacity-90 cursor-pointer"
              @click="emit('remove')"
            >
              <Trash2 class="size-4" />
            </button>
          </TooltipTrigger>
          <TooltipContent side="bottom">Hapus foto</TooltipContent>
        </Tooltip>
      </TooltipProvider>
    </template>
  </div>
</template>
