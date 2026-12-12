import { computed, ref } from 'vue'
import { LANDING_DEFAULTS } from '../../landing/data/landingDefaults'
import type { LandingContent, LandingSectionKey } from '../../landing/types'
import type { LandingSectionConfig } from '../data/landingFormConfig'
import {
  cloneLandingRecord,
  readPath,
  validateLandingFields,
  writePath,
} from '../domain/landingFormTree'
import type { LandingJson, LandingRecord } from '../types'

function toRecord<K extends LandingSectionKey>(
  value: LandingContent[K],
): LandingRecord {
  return JSON.parse(JSON.stringify(value)) as LandingRecord
}

export function useLandingSectionForm<K extends LandingSectionKey>(
  config: LandingSectionConfig,
  initial: LandingContent[K],
) {
  const baseline = ref<string>(JSON.stringify(initial))
  const state = ref<LandingRecord>(toRecord(initial))
  const errors = ref<Record<string, string>>({})

  const isDirty = computed(() => JSON.stringify(state.value) !== baseline.value)

  function getValue(path: string): LandingJson {
    return readPath(state.value, path)
  }

  function setValue(path: string, value: LandingJson): void {
    const next = cloneLandingRecord(state.value)
    writePath(next, path, value)
    state.value = next
    if (errors.value[path]) {
      const updated = { ...errors.value }
      delete updated[path]
      errors.value = updated
    }
  }

  function validateAll(): boolean {
    const found = validateLandingFields(config.fields, state.value)
    errors.value = found
    return Object.keys(found).length === 0
  }

  function fillDefaults(): void {
    state.value = toRecord(LANDING_DEFAULTS[config.key])
    errors.value = {}
  }

  function markClean(): void {
    baseline.value = JSON.stringify(state.value)
  }

  function resetTo(nextInitial: LandingContent[K]): void {
    const serialized = JSON.stringify(nextInitial)
    baseline.value = serialized
    state.value = JSON.parse(serialized) as LandingRecord
    errors.value = {}
  }

  return {
    state,
    errors,
    isDirty,
    getValue,
    setValue,
    validateAll,
    fillDefaults,
    markClean,
    resetTo,
  }
}
