<script setup lang="ts">
import { computed, ref } from 'vue'
import { Plus } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { ProfileArrayHelpers } from '../composables/createProfileArrayHelpers'
import { MAX_LIST_ITEMS, roleLevelProblem } from '../schemas/profileListSchemas'
import type { SchoolProfileNeed, SchoolProfileRole } from '../types'
import ProfileRowActions from './ProfileRowActions.vue'

const props = defineProps<{
  roles: readonly SchoolProfileRole[]
  needs: readonly SchoolProfileNeed[]
  disabled: boolean
  helpers: ProfileArrayHelpers
}>()

const LEVELS = [
  { value: 1, label: 'Tingkat 1 (paling atas)' },
  { value: 2, label: 'Tingkat 2' },
  { value: 3, label: 'Tingkat 3' },
]

const refusedRoleId = ref<string | null>(null)
const levelProblem = computed(() => roleLevelProblem(props.roles))

function needNames(roleId: string): string {
  return props.needs
    .filter((need) => need.roleId === roleId)
    .map((need) => need.label.trim() || 'urusan tanpa nama')
    .join(', ')
}

function remove(index: number) {
  const role = props.roles[index]
  if (!role) return
  if (needNames(role.id)) {
    refusedRoleId.value = role.id
    return
  }
  props.helpers.removeRole(index)
}
</script>

<template>
  <div class="space-y-3">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div>
        <p class="text-control font-medium">
          Jabatan ({{ roles.length }} dari maks. {{ MAX_LIST_ITEMS }})
        </p>
        <p class="text-xs text-muted-foreground">
          Satu jabatan di tingkat 1, paling banyak empat di tingkat 2 dan empat
          di tingkat 3.
        </p>
      </div>
      <Button
        type="button"
        variant="outline"
        :disabled="disabled || roles.length >= MAX_LIST_ITEMS"
        @click="helpers.addRole"
      >
        <Plus
          class="size-4"
          aria-hidden="true"
        />
        Tambah jabatan
      </Button>
    </div>

    <Alert
      v-if="levelProblem"
      variant="destructive"
    >
      <AlertDescription>{{ levelProblem }}</AlertDescription>
    </Alert>

    <p
      v-if="roles.length === 0"
      class="rounded-md border border-dashed p-4 text-center text-xs text-muted-foreground"
    >
      Belum ada jabatan.
    </p>

    <Card
      v-for="(role, index) in roles"
      :key="role.id"
      gap="none"
    >
      <CardHeader standard>
        <CardTitle size="md">
          Jabatan {{ index + 1 }}: {{ role.name || 'Belum diisi' }}
        </CardTitle>
        <ProfileRowActions
          :label="`jabatan ${index + 1}`"
          :is-first="index === 0"
          :is-last="index === roles.length - 1"
          :disabled="disabled"
          @move="helpers.moveRole(index, index + $event)"
          @remove="remove(index)"
        />
      </CardHeader>
      <CardContent
        variant="standard"
        class="space-y-3"
      >
        <Alert
          v-if="refusedRoleId === role.id && needNames(role.id)"
          variant="destructive"
        >
          <AlertDescription>
            Jabatan ini belum bisa dihapus karena masih menangani:
            {{ needNames(role.id) }}. Pindahkan urusan itu ke jabatan lain dulu.
          </AlertDescription>
        </Alert>
        <div class="grid gap-3 sm:grid-cols-2">
          <FloatingField
            v-slot="{ componentField }"
            :name="`structure.roles[${index}].name`"
            label="Nama Jabatan"
            required
          >
            <FormControl>
              <Input
                v-bind="componentField"
                maxlength="80"
                :disabled="disabled"
              />
            </FormControl>
          </FloatingField>
          <FloatingField
            v-slot="{ componentField }"
            :name="`structure.roles[${index}].level`"
            label="Tingkat"
            required
          >
            <Select
              v-bind="componentField"
              :disabled="disabled"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue placeholder="Pilih tingkat" />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem
                  v-for="level in LEVELS"
                  :key="level.value"
                  :value="level.value"
                >
                  {{ level.label }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingField>
        </div>
        <FloatingField
          v-slot="{ componentField }"
          :name="`structure.roles[${index}].duty`"
          label="Tugas"
          required
        >
          <FormControl>
            <Textarea
              v-bind="componentField"
              rows="2"
              maxlength="300"
              :disabled="disabled"
            />
          </FormControl>
        </FloatingField>
      </CardContent>
    </Card>
  </div>
</template>
