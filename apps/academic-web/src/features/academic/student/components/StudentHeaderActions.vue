<script setup lang="ts">
import { ArrowLeftRight, Plus } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@mts241alikhlash/ui/dropdown-menu'

defineProps<{
  canCreate: boolean
  canImport: boolean
}>()

const emit = defineEmits<{
  create: []
  openImportExport: []
}>()
</script>

<template>
  <div class="flex items-center gap-2">
    <div class="hidden items-center gap-2 sm:flex">
      <Button
        v-if="canImport"
        variant="outline"
        @click="emit('openImportExport')"
      >
        <ArrowLeftRight class="size-4" />
        Import / Export
      </Button>
      <Button
        v-if="canCreate"
        @click="emit('create')"
      >
        <Plus class="size-4" />
        Tambah Siswa
      </Button>
    </div>

    <div
      v-if="canCreate"
      class="flex sm:hidden"
    >
      <DropdownMenu>
        <DropdownMenuTrigger as-child>
          <Button size="sm">
            <Plus class="size-4" />
            Tambah
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent
          align="end"
          class="w-48"
        >
          <DropdownMenuItem @click="emit('create')">
            <Plus class="mr-2 size-4 text-muted-foreground" />
            Tambah Siswa
          </DropdownMenuItem>
          <DropdownMenuItem
            v-if="canImport"
            @click="emit('openImportExport')"
          >
            <ArrowLeftRight class="mr-2 size-4 text-muted-foreground" />
            Import / Export
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
    </div>
  </div>
</template>
