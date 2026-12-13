<script setup lang="ts">
import { Check, ChevronDown } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Command,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
} from '@mts241alikhlash/ui/command'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from '@mts241alikhlash/ui/popover'
import type { ClassroomOption } from '../types'

const props = defineProps<{
  gradeId: string
  classrooms: ClassroomOption[]
  visibleClassrooms: ClassroomOption[]
}>()

function toIds(value: unknown): string[] {
  return Array.isArray(value) ? value.map(String) : []
}

function classroomSummary(ids: string[]): string {
  if (props.gradeId === '') return 'Pilih tingkat dulu'
  if (props.visibleClassrooms.length === 0) return 'Belum ada kelas aktif'
  if (ids.length === 0) return 'Pilih kelas'
  return props.classrooms
    .filter((room) => ids.includes(room.id))
    .map((room) => room.label)
    .join(', ')
}

function toggleClassroom(
  current: string[],
  id: string,
  checked: boolean,
  update: (next: string[]) => void,
) {
  update(checked ? [...current, id] : current.filter((item) => item !== id))
}
</script>

<template>
  <FloatingField
    v-slot="{ rawValue, handleChange }"
    name="classroomIds"
    label="Kelas yang ikut"
    always-float
  >
    <div class="content-start">
      <Popover>
        <PopoverTrigger as-child>
          <FormControl>
            <Button
              type="button"
              variant="outline"
              role="combobox"
              :disabled="visibleClassrooms.length === 0"
              :class="[
                'h-[var(--control-h-md,2rem)] w-full justify-between border-input bg-transparent font-normal hover:bg-transparent',
                toIds(rawValue).length === 0 && 'text-muted-foreground',
              ]"
            >
              <span class="truncate">{{
                classroomSummary(toIds(rawValue))
              }}</span>
              <ChevronDown class="ml-2 size-3.5 shrink-0 opacity-50" />
            </Button>
          </FormControl>
        </PopoverTrigger>
        <PopoverContent
          class="w-[var(--reka-popover-trigger-width)] p-0"
          align="start"
        >
          <Command>
            <CommandInput placeholder="Cari kelas..." />
            <CommandList>
              <CommandEmpty>Tidak ditemukan.</CommandEmpty>
              <CommandGroup>
                <CommandItem
                  value="Pilih semua"
                  @select.prevent="
                    handleChange(
                      toIds(rawValue).length === visibleClassrooms.length
                        ? []
                        : visibleClassrooms.map((room) => room.id),
                    )
                  "
                >
                  <Check
                    :class="[
                      'size-3.5',
                      visibleClassrooms.length > 0 &&
                      toIds(rawValue).length === visibleClassrooms.length
                        ? 'opacity-100'
                        : 'opacity-0',
                    ]"
                  />
                  Pilih semua
                </CommandItem>
                <CommandItem
                  v-for="room in visibleClassrooms"
                  :key="room.id"
                  :value="room.label"
                  @select.prevent="
                    toggleClassroom(
                      toIds(rawValue),
                      room.id,
                      !toIds(rawValue).includes(room.id),
                      handleChange,
                    )
                  "
                >
                  <Check
                    :class="[
                      'size-3.5',
                      toIds(rawValue).includes(room.id)
                        ? 'opacity-100'
                        : 'opacity-0',
                    ]"
                  />
                  {{ room.label }}
                </CommandItem>
              </CommandGroup>
            </CommandList>
          </Command>
        </PopoverContent>
      </Popover>
    </div>
  </FloatingField>
</template>
