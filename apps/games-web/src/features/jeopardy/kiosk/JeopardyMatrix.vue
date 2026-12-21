<script setup lang="ts">
import { computed } from 'vue'
import { Check, X } from '@lucide/vue'
import type { JeopardyColumn } from '../domain/types'

const props = defineProps<{
  columns: JeopardyColumn[]
}>()

const emit = defineEmits<{
  openCell: [cellId: string]
}>()

const maxRows = computed(() =>
  Math.max(1, ...props.columns.map((c) => c.cells.length)),
)

const colHeaderColors = [
  'from-sky-500 to-blue-700 border-sky-300/60',
  'from-emerald-500 to-teal-700 border-emerald-300/60',
  'from-violet-500 to-purple-700 border-violet-300/60',
  'from-amber-500 to-orange-600 border-amber-300/60',
  'from-rose-500 to-pink-700 border-rose-300/60',
] as const

function headerClass(idx: number): string {
  return colHeaderColors[idx % colHeaderColors.length] ?? colHeaderColors[0]
}
</script>

<template>
  <div class="min-h-0 flex-1 px-4 pb-4 pt-1">
    <section
      class="grid h-full w-full gap-3"
      :style="{
        gridTemplateColumns: `repeat(${columns.length}, minmax(0, 1fr))`,
      }"
    >
      <div
        v-for="(col, cIdx) in columns"
        :key="col.id"
        class="grid min-h-0 gap-3"
        :style="{
          gridTemplateRows: `auto repeat(${maxRows}, minmax(0, 1fr))`,
        }"
      >
        <div
          class="flex items-center justify-center rounded-2xl border-2 bg-gradient-to-b px-3 py-3 text-center shadow-lg"
          :class="headerClass(cIdx)"
        >
          <h2
            class="font-game line-clamp-2 text-lg font-bold leading-tight text-white sm:text-xl"
          >
            {{ col.title }}
          </h2>
        </div>

        <button
          v-for="cell in col.cells"
          :key="cell.id"
          type="button"
          :data-testid="`jeopardy-${cell.id}`"
          :disabled="cell.status === 'RESOLVED'"
          class="mystery-tile group flex h-full w-full min-h-0 items-center justify-center rounded-2xl border-2 transition disabled:cursor-not-allowed"
          :class="
            cell.status === 'RESOLVED'
              ? 'border-slate-800/80 bg-slate-950/55 text-slate-500 shadow-inner'
              : 'border-indigo-400/50 border-b-indigo-950 bg-gradient-to-b from-blue-700 via-indigo-800 to-indigo-950 shadow-lg shadow-indigo-950/60 hover:border-amber-300'
          "
          @click="emit('openCell', cell.id)"
        >
          <template v-if="cell.status === 'CLOSED'">
            <span
              class="font-game text-4xl font-bold tracking-tight text-amber-300 tabular-nums drop-shadow-[0_4px_6px_rgba(0,0,0,0.65)] transition-transform duration-200 group-hover:scale-110 sm:text-5xl"
            >
              {{ cell.points }}
            </span>
          </template>

          <template v-else>
            <div
              class="modal-pop flex size-11 items-center justify-center rounded-xl border-2"
              :class="
                cell.outcome === 'CORRECT'
                  ? 'border-emerald-400/60 bg-emerald-950/80 text-emerald-300'
                  : 'border-rose-400/60 bg-rose-950/80 text-rose-300'
              "
            >
              <Check
                v-if="cell.outcome === 'CORRECT'"
                class="size-6"
              />
              <X
                v-else
                class="size-6"
              />
            </div>
          </template>
        </button>
      </div>
    </section>
  </div>
</template>
