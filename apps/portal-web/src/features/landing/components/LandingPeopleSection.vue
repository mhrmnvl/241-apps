<script setup lang="ts">
import { useQuery } from '@tanstack/vue-query'
import { Button } from '@mts241alikhlash/ui/button'
import { computed, ref } from 'vue'
import { EMPLOYEE_MESSAGE_KEY } from '@/features/employee-message'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import PartUnavailable from '@/shared/components/PartUnavailable.vue'
import RowHints from '@/shared/components/RowHints.vue'
import { landingApi } from '../api/landingApi'
import {
  PERSON_GROUPS,
  SAMPLE_LEADERS,
  SAMPLE_STAFF,
  type Person,
  type PersonGroup,
} from '../data/samplePeople'
import type { SchoolLeadershipMember } from '../types'
import { schoolPeople } from '../utils/schoolPeople'
import LandingSectionHead from './LandingSectionHead.vue'

const props = defineProps<{ leadership: SchoolLeadershipMember[] }>()

const {
  data: messages,
  isSuccess,
  isPending,
  isLoadingError,
  refetch,
} = useQuery({
  queryKey: [...EMPLOYEE_MESSAGE_KEY, 'public'],
  queryFn: landingApi.getEmployeeMessages,
  staleTime: 60_000,
})

const activeGroup = ref<PersonGroup | null>(null)
const pressedId = ref<string | null>()

const known = computed(() =>
  schoolPeople(props.leadership, messages.value ?? []),
)
const isSample = computed(() => isSuccess.value && known.value.length === 0)
const people = computed(() =>
  isSample.value ? [...SAMPLE_LEADERS, ...SAMPLE_STAFF] : known.value,
)
const groups = computed(() => {
  const filled = PERSON_GROUPS.filter((group) =>
    people.value.some((person) => person.group === group),
  )
  const hasOthers = people.value.some((person) => !person.group)
  return filled.length + Number(hasOthers) > 1 ? filled : []
})
const shownGroup = computed(
  () => groups.value.find((group) => group === activeGroup.value) ?? null,
)
const visiblePeople = computed(() =>
  people.value.filter(
    (person) => !shownGroup.value || person.group === shownGroup.value,
  ),
)
const firstWithMessage = computed(() =>
  people.value.find((person) => person.message),
)
const openId = computed(() =>
  pressedId.value === undefined ? firstWithMessage.value?.id : pressedId.value,
)

function press({ id, message }: Person) {
  if (message) pressedId.value = openId.value === id ? null : id
}

function initials(name: string): string {
  return name
    .split(/\s+/)
    .slice(0, 2)
    .map((word) => word.charAt(0).toUpperCase())
    .join('')
}
</script>

<template>
  <section
    id="guru"
    class="people-section"
    aria-labelledby="people-heading"
  >
    <LandingSectionHead
      id="people-heading"
      title="Pimpinan, guru, dan tenaga kependidikan"
      :lead="
        firstWithMessage
          ? 'Ketuk potretnya untuk membaca pesan mereka.'
          : undefined
      "
      :is-sample="isSample"
    />
    <div
      v-if="groups.length"
      class="marker-tabs sliding-row"
      role="group"
      aria-label="Kelompok"
    >
      <Button
        v-for="group in [null, ...groups]"
        :key="group ?? 'all'"
        class="marker-tab"
        variant="ghost"
        type="button"
        :aria-pressed="shownGroup === group"
        @click="activeGroup = group"
      >
        {{ group ?? 'Semua' }}
      </Button>
      <RowHints />
    </div>
    <p
      v-if="isPending && people.length === 0"
      role="status"
    >
      Memuat pesan guru...
    </p>
    <ul
      v-if="people.length"
      class="people-grid"
    >
      <li
        v-for="person in visiblePeople"
        :key="person.id"
        :class="{ 'person-expanded': openId === person.id }"
      >
        <component
          :is="person.message ? 'button' : 'div'"
          class="person"
          v-bind="
            person.message
              ? { type: 'button', 'aria-expanded': openId === person.id }
              : {}
          "
          @click="press(person)"
        >
          <span class="person-arch">
            <span
              v-if="openId === person.id"
              class="person-message"
            >
              {{ person.message }}
            </span>
            <span
              v-else
              class="person-initials"
              aria-hidden="true"
            >
              {{ initials(person.name) }}
            </span>
          </span>
          <span class="person-name">{{ person.name }}</span>
          <span
            v-if="person.role"
            class="person-role"
            >{{ person.role }}</span
          >
        </component>
      </li>
    </ul>
    <PartUnavailable
      v-if="isLoadingError"
      class="people-failed"
      :retry="refetch"
    />
    <ChoiceArrow
      :choice="shownGroup"
      from=".marker-tab[aria-pressed='true']"
      to=".people-grid .person-arch"
    />
  </section>
</template>
