<script setup lang="ts">
import { useId } from 'vue'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { ACCOUNT_TYPE_LABELS, NORMAL_BALANCE_LABELS } from '../../shared/config'
import type { AccountItem } from '../../shared/types'

defineProps<{
  typeFilter: 'ALL' | AccountItem['type']
  normalBalanceFilter: 'ALL' | AccountItem['normalBalance']
  kindFilter: 'ALL' | 'POSTING' | 'HEADER'
  statusFilter: 'ALL' | 'ACTIVE' | 'INACTIVE'
  compact?: boolean
  typeTestId?: string
}>()

const emit = defineEmits<{
  'update:typeFilter': [value: 'ALL' | AccountItem['type']]
  'update:normalBalanceFilter': [value: 'ALL' | AccountItem['normalBalance']]
  'update:kindFilter': [value: 'ALL' | 'POSTING' | 'HEADER']
  'update:statusFilter': [value: 'ALL' | 'ACTIVE' | 'INACTIVE']
}>()

const typeFieldId = useId()
const balanceFieldId = useId()
const kindFieldId = useId()
const statusFieldId = useId()
</script>

<template>
  <FloatingLabelField
    label="Tipe"
    :for="typeFieldId"
    :class="compact ? 'w-fit min-w-28' : 'w-fit min-w-32'"
    :data-testid="typeTestId"
    floating
  >
    <Select
      :model-value="typeFilter"
      @update:model-value="
        (val) => emit('update:typeFilter', val as 'ALL' | AccountItem['type'])
      "
    >
      <SelectTrigger
        :id="typeFieldId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
        <SelectItem
          v-for="(label, key) in ACCOUNT_TYPE_LABELS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Saldo Normal"
    :for="balanceFieldId"
    :class="compact ? 'w-fit min-w-28' : 'w-fit min-w-32'"
    floating
  >
    <Select
      :model-value="normalBalanceFilter"
      @update:model-value="
        (val) =>
          emit(
            'update:normalBalanceFilter',
            val as 'ALL' | AccountItem['normalBalance'],
          )
      "
    >
      <SelectTrigger
        :id="balanceFieldId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
        <SelectItem
          v-for="(label, key) in NORMAL_BALANCE_LABELS"
          :key="key"
          :value="key"
        >
          {{ label }}
        </SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Jenis"
    :for="kindFieldId"
    :class="compact ? 'w-fit min-w-24' : 'w-fit min-w-28'"
    floating
  >
    <Select
      :model-value="kindFilter"
      @update:model-value="
        (val) => emit('update:kindFilter', val as 'ALL' | 'POSTING' | 'HEADER')
      "
    >
      <SelectTrigger
        :id="kindFieldId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
        <SelectItem value="POSTING">Posting</SelectItem>
        <SelectItem value="HEADER">Header</SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>

  <FloatingLabelField
    label="Status"
    :for="statusFieldId"
    :class="compact ? 'w-fit min-w-24' : 'w-fit min-w-28'"
    floating
  >
    <Select
      :model-value="statusFilter"
      @update:model-value="
        (val) =>
          emit('update:statusFilter', val as 'ALL' | 'ACTIVE' | 'INACTIVE')
      "
    >
      <SelectTrigger
        :id="statusFieldId"
        class="w-full"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem value="ALL">Semua</SelectItem>
        <SelectItem value="ACTIVE">Aktif</SelectItem>
        <SelectItem value="INACTIVE">Nonaktif</SelectItem>
      </SelectContent>
    </Select>
  </FloatingLabelField>
</template>
