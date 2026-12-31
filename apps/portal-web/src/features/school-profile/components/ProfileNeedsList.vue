<script setup lang="ts">
import { Plus, Trash2 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import { MAX_LIST_ITEMS } from '../schemas/profileListSchemas'
import type { SchoolProfileNeed, SchoolProfileRole } from '../types'

defineProps<{
  roles: readonly SchoolProfileRole[]
  needs: readonly SchoolProfileNeed[]
  disabled: boolean
  helpers: ProfileArrayHelpers
}>()
</script>

<template>
  <div class="space-y-3">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div>
        <p class="text-control font-medium">
          Urusan ({{ needs.length }} dari maks. {{ MAX_LIST_ITEMS }})
        </p>
        <p class="text-xs text-muted-foreground">
          Hal yang sering ditanyakan orang tua, dan jabatan yang menanganinya.
        </p>
      </div>
      <Button
        type="button"
        variant="outline"
        :disabled="
          disabled || roles.length === 0 || needs.length >= MAX_LIST_ITEMS
        "
        @click="helpers.addNeed"
      >
        <Plus
          class="size-4"
          aria-hidden="true"
        />
        Tambah urusan
      </Button>
    </div>

    <p
      v-if="needs.length === 0"
      class="rounded-md border border-dashed p-4 text-center text-xs text-muted-foreground"
    >
      {{
        roles.length === 0
          ? 'Tambahkan jabatan dulu, lalu isi urusannya.'
          : 'Belum ada urusan.'
      }}
    </p>

    <div
      v-for="(_, index) in needs"
      :key="index"
      class="flex items-start gap-2"
    >
      <div class="grid min-w-0 flex-1 gap-2 sm:grid-cols-2">
        <FloatingField
          v-slot="{ componentField }"
          :name="`structure.needs[${index}].label`"
          :label="`Urusan ${index + 1}`"
          required
        >
          <FormControl>
            <Input
              v-bind="componentField"
              maxlength="60"
              :disabled="disabled"
            />
          </FormControl>
        </FloatingField>
        <FloatingField
          v-slot="{ componentField }"
          :name="`structure.needs[${index}].roleId`"
          label="Ditangani"
          required
        >
          <Select
            v-bind="componentField"
            :disabled="disabled"
          >
            <FormControl>
              <SelectTrigger class="w-full">
                <SelectValue placeholder="Pilih jabatan" />
              </SelectTrigger>
            </FormControl>
            <SelectContent>
              <SelectItem
                v-for="role in roles"
                :key="role.id"
                :value="role.id"
              >
                {{ role.name || 'Jabatan tanpa nama' }}
              </SelectItem>
            </SelectContent>
          </Select>
        </FloatingField>
      </div>
      <Button
        type="button"
        variant="outline"
        size="icon"
        class="mt-3 shrink-0"
        :aria-label="`Hapus urusan ${index + 1}`"
        :disabled="disabled"
        @click="helpers.removeNeed(index)"
      >
        <Trash2
          class="size-4"
          aria-hidden="true"
        />
      </Button>
    </div>
  </div>
</template>
