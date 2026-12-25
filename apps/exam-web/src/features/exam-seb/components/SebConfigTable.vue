<script setup lang="ts">
import { Download, Trash2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { Switch } from '@mts241alikhlash/ui/switch'
import { sebFileUrl, type SebConfig } from '../api/examSebApi'

defineProps<{
  configs: SebConfig[]
}>()

const emit = defineEmits<{
  toggleActive: [item: SebConfig, isActive: boolean]
  requestDelete: [item: SebConfig]
}>()
</script>

<template>
  <ul class="divide-y rounded-md border">
    <li
      v-for="item in configs"
      :key="item.id"
      class="flex flex-wrap items-center gap-3 p-3"
    >
      <div class="min-w-0 flex-1">
        <p class="truncate text-sm font-medium">{{ item.name }}</p>
        <p class="text-xs text-muted-foreground">
          {{ item.configKey.slice(0, 8) }}…
        </p>
      </div>
      <Switch
        :model-value="item.isActive"
        :aria-label="`Aktifkan ${item.name}`"
        :data-test="`seb-active-${item.id}`"
        @update:model-value="
          (value: boolean) => emit('toggleActive', item, value)
        "
      />
      <a
        :href="sebFileUrl(item.id)"
        download
        :aria-label="`Unduh ${item.name}`"
        :data-test="`seb-download-${item.id}`"
        class="inline-flex size-9 items-center justify-center rounded-md hover:bg-muted"
      >
        <Download aria-hidden="true" />
      </a>
      <Button
        variant="ghost"
        size="icon"
        :aria-label="`Hapus ${item.name}`"
        :data-test="`seb-delete-${item.id}`"
        @click="emit('requestDelete', item)"
      >
        <Trash2 aria-hidden="true" />
      </Button>
    </li>
  </ul>
</template>
