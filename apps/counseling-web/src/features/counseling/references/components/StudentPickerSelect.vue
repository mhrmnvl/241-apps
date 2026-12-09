<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { Check, ChevronDown, Search } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { FormControl } from '@mts241alikhlash/ui/form'
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from '@mts241alikhlash/ui/popover'
import { cn } from '@mts241alikhlash/web-shared/utils/utils'
import {
  formatStudentLabel,
  useMergedStudentOptions,
} from '../composables/useMergedStudentOptions'
import type { StudentSearchItem } from '../types'

const props = defineProps<{
  studentId: string
  students: readonly StudentSearchItem[]
  searchTerm: string
  isPending: boolean
  isFetching: boolean
  isError: boolean
  disabled?: boolean
  placeholder: string
  searchPlaceholder: string
}>()

const emit = defineEmits<{
  select: [payload: { id: string; student: StudentSearchItem | null }]
  'update:searchTerm': [value: string]
  retry: []
}>()

const open = ref(false)
const searchInputRef = ref<HTMLInputElement | null>(null)

watch(open, async (isOpen) => {
  if (!isOpen) return
  await nextTick()
  searchInputRef.value?.focus()
})

const { mergedStudents, selectedLabel, rememberSelected } =
  useMergedStudentOptions(
    () => props.studentId,
    () => props.students,
    () => props.isPending,
  )

const placeholderText = computed(() =>
  props.isPending ? 'Memuat santri...' : props.placeholder,
)

function onSearchInput(event: Event) {
  const target = event.target
  if (target instanceof HTMLInputElement) {
    emit('update:searchTerm', target.value)
  }
}

function onSelect(item: StudentSearchItem) {
  rememberSelected(item)
  emit('select', { id: item.id, student: item })
  emit('update:searchTerm', '')
  open.value = false
}
</script>

<template>
  <Popover v-model:open="open">
    <PopoverTrigger as-child>
      <FormControl>
        <Button
          type="button"
          variant="outline"
          role="combobox"
          :aria-expanded="open"
          :disabled="disabled"
          :class="
            cn(
              'h-[var(--control-h-md,2rem)] w-full justify-between border-input bg-transparent hover:bg-transparent aria-expanded:bg-transparent aria-expanded:border-ring font-normal',
              !selectedLabel && 'text-muted-foreground',
            )
          "
        >
          <span class="truncate">{{ selectedLabel || placeholderText }}</span>
          <ChevronDown
            class="ml-2 size-[var(--icon-control,0.875rem)] shrink-0 opacity-50"
          />
        </Button>
      </FormControl>
    </PopoverTrigger>
    <PopoverContent
      class="w-[var(--reka-popover-trigger-width)] p-0"
      align="start"
    >
      <div class="p-1 pb-0">
        <div
          class="border-input bg-transparent dark:bg-input/30 flex h-[var(--control-h-md,2rem)] items-center gap-2 rounded-md border px-2"
        >
          <Search
            class="size-[var(--icon-control,0.875rem)] shrink-0 opacity-50"
          />
          <input
            ref="searchInputRef"
            :value="searchTerm"
            type="text"
            autocomplete="off"
            aria-label="Cari nama atau NIS santri"
            :placeholder="searchPlaceholder"
            class="placeholder:text-muted-foreground flex w-full bg-transparent text-control outline-hidden disabled:cursor-not-allowed disabled:opacity-50"
            @input="onSearchInput"
            @keydown.escape.prevent="open = false"
          />
        </div>
      </div>
      <div
        role="listbox"
        class="max-h-60 overflow-y-auto p-1"
      >
        <div
          v-if="isError"
          role="alert"
          class="flex flex-col items-center gap-2 px-3 py-4 text-center"
        >
          <p class="text-control text-destructive">
            Gagal memuat daftar santri.
          </p>
          <Button
            type="button"
            variant="outline"
            size="sm"
            data-testid="student-picker-retry"
            @click="emit('retry')"
          >
            Coba lagi
          </Button>
        </div>
        <p
          v-else-if="(isPending || isFetching) && mergedStudents.length === 0"
          class="px-3 py-4 text-center text-control text-muted-foreground"
        >
          Memuat santri...
        </p>
        <p
          v-else-if="mergedStudents.length === 0"
          class="px-3 py-4 text-center text-control text-muted-foreground"
        >
          Santri tidak ditemukan.
        </p>
        <template v-else>
          <button
            v-for="item in mergedStudents"
            :key="item.id"
            type="button"
            role="option"
            :aria-selected="studentId === item.id"
            class="hover:bg-accent hover:text-accent-foreground focus-visible:bg-accent focus-visible:text-accent-foreground relative flex min-h-[var(--control-h-md,2rem)] w-full cursor-default items-center gap-2 rounded-md px-2.5 py-1.5 text-left text-control outline-hidden select-none"
            @click="onSelect(item)"
          >
            <Check
              :class="
                cn(
                  'size-[var(--icon-control,0.875rem)] shrink-0',
                  studentId === item.id ? 'opacity-100' : 'opacity-0',
                )
              "
            />
            <span class="truncate">{{ formatStudentLabel(item) }}</span>
          </button>
        </template>
      </div>
    </PopoverContent>
  </Popover>
</template>
