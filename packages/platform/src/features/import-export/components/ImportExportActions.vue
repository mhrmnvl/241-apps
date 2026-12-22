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
  createLabel: string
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
        type="button"
        variant="outline"
        size="sm"
        @click="emit('openImportExport')"
      >
        <ArrowLeftRight class="size-4" />
        Import / Export
      </Button>
      <Button
        v-if="canCreate"
        type="button"
        size="sm"
        @click="emit('create')"
      >
        <Plus class="size-4" />
        {{ createLabel }}
      </Button>
    </div>

    <div
      v-if="canCreate || canImport"
      class="flex sm:hidden"
    >
      <DropdownMenu>
        <DropdownMenuTrigger as-child>
          <Button
            type="button"
            size="sm"
            class="gap-1 px-3"
          >
            <Plus class="size-4" />
            Tambah
          </Button>
        </DropdownMenuTrigger>
        <DropdownMenuContent
          align="end"
          class="w-48"
        >
          <DropdownMenuItem
            v-if="canCreate"
            @click="emit('create')"
          >
            <Plus class="mr-2 size-4 text-muted-foreground" />
            {{ createLabel }}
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
