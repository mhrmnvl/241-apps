<script setup lang="ts">
import { computed } from 'vue'
import { Plus } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import type { ProfileListPath } from '../composables/createProfileListHelpers'
import ProfileExampleButton from './ProfileExampleButton.vue'
import ProfilePartError from './ProfilePartError.vue'
import ProfileRowActions from './ProfileRowActions.vue'

const {
  path,
  names,
  noun,
  hint,
  max,
  blank,
  example,
  disabled,
  helpers,
  canMove = true,
  emptyNote = 'Bagian ini tidak tampil di situs selama kosong.',
} = defineProps<{
  path: ProfileListPath
  names: readonly string[]
  noun: string
  hint: string
  max: number
  blank: object
  example?: () => object[]
  disabled: boolean
  helpers: ProfileArrayHelpers
  canMove?: boolean
  emptyNote?: string
}>()

const title = computed(() => noun.charAt(0).toUpperCase() + noun.slice(1))
</script>

<template>
  <div class="space-y-3">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div>
        <p class="text-control font-medium">
          {{ title }} ({{ names.length }} dari maks. {{ max }})
        </p>
        <p class="text-xs text-muted-foreground">{{ hint }}</p>
      </div>
      <div class="flex flex-wrap gap-2">
        <ProfileExampleButton
          v-if="example"
          :replaces="names.length > 0 ? `${names.length} ${noun}` : null"
          :disabled="disabled"
          @fill="helpers.setPart(path, example?.() ?? [])"
        />
        <Button
          type="button"
          variant="outline"
          :disabled="disabled || names.length >= max"
          @click="helpers.addRow(path, blank)"
        >
          <Plus
            class="size-4"
            aria-hidden="true"
          />
          Tambah {{ noun }}
        </Button>
      </div>
    </div>

    <p
      v-if="names.length === 0"
      class="rounded-md border border-dashed p-4 text-center text-xs text-muted-foreground"
    >
      Belum ada {{ noun }}. {{ emptyNote }}
    </p>
    <ProfilePartError :name="path" />

    <Card
      v-for="(name, index) in names"
      :key="index"
      gap="none"
    >
      <CardHeader standard>
        <CardTitle size="md">
          {{ title }} {{ index + 1 }}: {{ name || 'Belum diisi' }}
        </CardTitle>
        <ProfileRowActions
          :label="`${noun} ${index + 1}`"
          :is-first="index === 0"
          :is-last="index === names.length - 1"
          :disabled="disabled"
          :can-move="canMove"
          @move="helpers.moveRow(path, index, index + $event)"
          @remove="helpers.removeRow(path, index)"
        />
      </CardHeader>
      <CardContent
        variant="standard"
        class="space-y-3"
      >
        <slot
          :index="index"
          :row="`${path}[${index}]`"
        />
      </CardContent>
    </Card>
  </div>
</template>
