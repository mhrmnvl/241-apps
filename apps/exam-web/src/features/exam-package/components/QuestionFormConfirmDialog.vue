<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import type { NamedOption } from '@/features/exam-bank/types'

defineProps<{
  open: boolean
  packageTitle: string
  validCount: number
  totalPoints: number
  manageAll: boolean
  batchAuthorId: string
  ownName: string
  teachers: NamedOption[]
  formError: string | null
  saving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  'update:batchAuthorId': [value: string]
  confirm: []
}>()
</script>

<template>
  <Dialog
    :open="open"
    :busy="saving"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Simpan Soal</DialogTitle>
        <DialogDescription>
          Periksa perubahan soal sebelum disimpan.
        </DialogDescription>
      </DialogHeader>
      <DialogBody class="space-y-3">
        <dl
          class="grid grid-cols-[6rem_auto_1fr] items-center gap-x-2 gap-y-2 text-control"
        >
          <dt class="text-muted-foreground">Paket</dt>
          <dd class="text-muted-foreground">:</dd>
          <dd class="min-w-0 truncate font-medium">{{ packageTitle }}</dd>
          <dt class="text-muted-foreground">Jumlah soal</dt>
          <dd class="text-muted-foreground">:</dd>
          <dd>{{ validCount }}</dd>
          <dt class="text-muted-foreground">Total poin</dt>
          <dd class="text-muted-foreground">:</dd>
          <dd>{{ totalPoints }}</dd>
          <dt class="text-muted-foreground">Penulis</dt>
          <dd class="text-muted-foreground">:</dd>
          <dd class="min-w-0">
            <Select
              v-if="manageAll"
              :model-value="batchAuthorId"
              @update:model-value="
                emit('update:batchAuthorId', String($event ?? ''))
              "
            >
              <SelectTrigger aria-label="Penulis soal">
                <SelectValue :placeholder="ownName" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem
                  v-for="teacher in teachers"
                  :key="teacher.id"
                  :value="teacher.id"
                >
                  {{ teacher.name }}
                </SelectItem>
              </SelectContent>
            </Select>
            <span
              v-else
              class="font-medium"
            >
              {{ ownName }}
            </span>
          </dd>
        </dl>
        <p
          v-if="formError"
          class="text-control text-destructive"
          role="alert"
        >
          {{ formError }}
        </p>
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="saving"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="saving"
          @click="emit('confirm')"
        >
          {{ saving ? 'Menyimpan…' : `Simpan ${validCount} soal` }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
