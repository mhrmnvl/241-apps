<script setup lang="ts">
import { X } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import { computed, ref } from 'vue'
import TextField from '@/shared/components/TextField.vue'
import ToolCard from '@/shared/components/ToolCard.vue'
import { readSavedList, saveList } from '@/shared/utils/savedList'
import { packTasks, unpackTasks, type Task } from '../utils/taskList'

const emit = defineEmits<{ done: [] }>()

const STORAGE_KEY = 'portal-tasks'
const MOST_TASKS = 12
const tasks = ref(unpackTasks(readSavedList(STORAGE_KEY)))
const text = ref('')
const left = computed(() => tasks.value.filter(({ isDone }) => !isDone).length)

function keep() {
  saveList(STORAGE_KEY, packTasks(tasks.value))
}

function add() {
  const name = text.value.trim()
  if (!name || tasks.value.length >= MOST_TASKS) return
  tasks.value.push({ text: name, isDone: false })
  text.value = ''
  keep()
}

function remove(index: number) {
  tasks.value.splice(index, 1)
  keep()
}

function check(task: Task) {
  task.isDone = !task.isDone
  keep()
  if (left.value === 0) emit('done')
}
</script>

<template>
  <ToolCard title="Tugas malam ini">
    <p
      class="tool-lead"
      role="status"
    >
      <template v-if="tasks.length === 0">
        Tulis tugasmu satu per satu. Tersimpan di perangkat ini saja.
      </template>
      <template v-else-if="left === 0">Beres semua. Istirahatlah.</template>
      <template v-else>{{ left }} lagi.</template>
    </p>
    <form
      class="task-form"
      @submit.prevent="add"
    >
      <TextField
        v-model="text"
        label="Tugas baru"
        maxlength="60"
        autocomplete="off"
        placeholder="Misalnya merangkum IPA"
      />
      <Button
        type="submit"
        :disabled="tasks.length >= MOST_TASKS"
      >
        Tambah
      </Button>
    </form>
    <ul
      v-if="tasks.length > 0"
      class="tasks"
    >
      <li
        v-for="(task, index) in tasks"
        :key="index"
      >
        <label class="checklist-item">
          <Checkbox
            :model-value="task.isDone"
            @update:model-value="check(task)"
          />
          <span :class="{ 'task--done': task.isDone }">{{ task.text }}</span>
        </label>
        <Button
          variant="ghost"
          size="icon"
          type="button"
          :aria-label="`Hapus ${task.text}`"
          @click="remove(index)"
        >
          <X aria-hidden="true" />
        </Button>
      </li>
    </ul>
  </ToolCard>
</template>
