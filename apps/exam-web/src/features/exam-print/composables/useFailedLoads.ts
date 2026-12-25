import { computed, ref } from 'vue'

export function useFailedLoads() {
  const retries = ref(new Map<string, () => void>())

  return {
    hasFailedLoad: computed(() => retries.value.size > 0),
    markFailed: (name: string, retry: () => void) => {
      retries.value.set(name, retry)
    },
    clearFailed: (name: string) => {
      retries.value.delete(name)
    },
    retryFailedLoads: () => {
      for (const retry of [...retries.value.values()]) retry()
    },
  }
}
