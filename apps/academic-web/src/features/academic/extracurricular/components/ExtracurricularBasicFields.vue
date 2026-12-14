<script setup lang="ts">
import { AlertCircle } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  type AcceptableValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import type { EmployeeRosterItem } from '@/features/academic/shared/roster/rosterApi'

defineProps<{
  idPrefix: string
  noneValue: string
  name: string
  supervisor: string
  description: string
  nameError?: string
  descriptionError?: string
  employees: EmployeeRosterItem[]
  canReadEmployees: boolean
  saving: boolean
}>()

const emit = defineEmits<{
  'update:name': [value: string]
  'update:supervisor': [value: AcceptableValue]
  'update:description': [value: string]
}>()
</script>

<template>
  <Alert
    v-if="!canReadEmployees"
    role="status"
  >
    <AlertCircle class="size-4" />
    <AlertDescription>
      Daftar pembina tidak dapat dimuat karena akun Anda tidak memiliki izin
      membaca data pegawai.
    </AlertDescription>
  </Alert>

  <div class="grid gap-4 sm:grid-cols-2">
    <FloatingLabelField
      label="Nama ekstrakurikuler"
      :for="`${idPrefix}-name`"
      :has-value="Boolean(name)"
      :error="nameError"
      required
    >
      <Input
        :id="`${idPrefix}-name`"
        :model-value="name"
        maxlength="100"
        :disabled="saving"
        @update:model-value="(val) => emit('update:name', String(val))"
      />
    </FloatingLabelField>

    <FloatingLabelField
      label="Pembina"
      :for="`${idPrefix}-supervisor`"
      always-float
    >
      <Select
        :model-value="supervisor"
        :disabled="saving || !canReadEmployees"
        @update:model-value="(val) => emit('update:supervisor', val)"
      >
        <SelectTrigger
          :id="`${idPrefix}-supervisor`"
          class="w-full"
        >
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem :value="noneValue">Belum ditentukan</SelectItem>
          <SelectItem
            v-for="e in employees"
            :key="e.id"
            :value="e.id"
          >
            {{ e.user?.profile?.name ?? e.nip ?? e.id }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingLabelField>
  </div>

  <FloatingLabelField
    label="Deskripsi"
    :for="`${idPrefix}-desc`"
    :has-value="Boolean(description)"
    :error="descriptionError"
  >
    <Textarea
      :id="`${idPrefix}-desc`"
      :model-value="description"
      rows="2"
      maxlength="500"
      class="resize-none"
      :disabled="saving"
      @update:model-value="(val) => emit('update:description', String(val))"
    />
  </FloatingLabelField>
</template>
