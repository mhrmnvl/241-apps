<script setup lang="ts">
import { ChevronDown, Plus } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@mts241alikhlash/ui/dropdown-menu'

defineProps<{
  canImport: boolean
}>()

const emit = defineEmits<{
  takeFromOther: []
  importFile: []
  addQuestion: []
}>()
</script>

<template>
  <div class="flex shrink-0 items-center gap-2">
    <DropdownMenu>
      <DropdownMenuTrigger as-child>
        <Button variant="outline">
          Ambil soal
          <ChevronDown class="size-4" />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <DropdownMenuItem @select="emit('takeFromOther')">
          Ambil dari paket lain
        </DropdownMenuItem>
        <DropdownMenuItem
          v-if="canImport"
          @select="emit('importFile')"
        >
          Impor Excel/Word
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
    <Button @click="emit('addQuestion')">
      <Plus class="size-4" />
      Tambah
    </Button>
  </div>
</template>
