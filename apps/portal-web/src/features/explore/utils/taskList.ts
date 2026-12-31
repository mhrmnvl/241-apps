import { packText, unpackText } from '@/shared/utils/savedList'

export interface Task {
  text: string
  isDone: boolean
}

export function packTasks(tasks: Task[]): string[] {
  return tasks.map(({ text, isDone }) => `${isDone ? 1 : 0}:${packText(text)}`)
}

export function unpackTasks(saved: string[]): Task[] {
  return saved
    .map((entry) => ({
      text: unpackText(entry.slice(2)),
      isDone: entry.startsWith('1:'),
    }))
    .filter(({ text }) => text !== '')
}
