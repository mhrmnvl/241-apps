<script setup lang="ts">
import { Button } from '@mts241alikhlash/ui/button'
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import ChoiceArrow from '@/shared/components/ChoiceArrow.vue'
import { toggled } from '@/shared/utils/toggled'
import ball from '../assets/coretan-club-ball.svg'
import book from '../assets/coretan-club-book.svg'
import camera from '../assets/coretan-club-camera.svg'
import drum from '../assets/coretan-club-drum.svg'
import flag from '../assets/coretan-club-flag.svg'
import pen from '../assets/coretan-club-pen.svg'
import robot from '../assets/coretan-club-robot.svg'
import star from '../assets/coretan-club-star.svg'
import target from '../assets/coretan-club-target.svg'
import voice from '../assets/coretan-club-voice.svg'
import { SAMPLE_CLUBS, type Club } from '../data/sampleActivities'
import type { SchoolAcademicExtracurricular } from '../types'
import { clubInterests, interestsOf, matchClubs } from '../utils/clubMatch'
import { clubPicture } from '../utils/clubPicture'
import { scheduleText } from '../utils/schoolTimes'
import LandingSectionHead from './LandingSectionHead.vue'

const props = defineProps<{
  extracurriculars: SchoolAcademicExtracurricular[]
}>()

const drawings = {
  ball,
  book,
  camera,
  drum,
  flag,
  pen,
  robot,
  star,
  target,
  voice,
}
const LEAST_SHOWN = 4
const ROWS_SHOWN = 2

const pressed = ref<string[]>([])
const isOpen = ref(false)
const section = ref<HTMLElement | null>(null)
const few = ref(LEAST_SHOWN)
let sizes: ResizeObserver | undefined

const clubs = computed<Club[]>(() =>
  props.extracurriculars.length
    ? props.extracurriculars.map(({ id, name, description, schedules }) => ({
        id,
        name,
        description: description ?? '',
        times: schedules?.map(scheduleText) ?? [],
      }))
    : SAMPLE_CLUBS,
)
const interests = computed(() => {
  const present = interestsOf(clubs.value)
  return present.length > 1 ? present : []
})
const picked = computed(() =>
  pressed.value.filter((interest) => interests.value.includes(interest)),
)
const matches = computed(() => matchClubs(clubs.value, picked.value))
const shown = computed(() =>
  isOpen.value ? matches.value : matches.value.slice(0, few.value),
)

function fitRows(list: Element) {
  const columns = getComputedStyle(list).gridTemplateColumns.split(' ').length
  few.value = Math.max(LEAST_SHOWN, columns * ROWS_SHOWN)
}

onMounted(() => {
  const list = section.value?.querySelector('.clubs-list')
  if (!list) return
  fitRows(list)
  sizes = new ResizeObserver(() => fitRows(list))
  sizes.observe(list)
})
onBeforeUnmount(() => sizes?.disconnect())

async function toggleAll() {
  isOpen.value = !isOpen.value
  await nextTick()
  if (!isOpen.value) return
  section.value?.querySelectorAll<HTMLElement>('.club')[few.value]?.focus()
}
</script>

<template>
  <section
    id="ekskul"
    ref="section"
    class="clubs-section"
    aria-labelledby="clubs-heading"
  >
    <div class="clubs-filters">
      <div>
        <LandingSectionHead
          id="clubs-heading"
          title="Ekstrakurikuler"
          :lead="
            interests.length > 0
              ? 'Pilih minat, boleh lebih dari satu.'
              : undefined
          "
          :is-sample="extracurriculars.length === 0"
        />
        <p
          class="clubs-count"
          role="status"
        >
          <template v-if="picked.length === 0">
            Ada {{ clubs.length }} pilihan ekskul.
          </template>
          <template v-else
            >{{ matches.length }} ekskul cocok dengan pilihan ini.</template
          >
        </p>
      </div>
      <div
        v-if="interests.length > 0"
        class="clubs-choices scattered"
        role="group"
        aria-label="Minat"
      >
        <Button
          v-for="interest in interests"
          :key="interest"
          class="marker-chip"
          :variant="picked.includes(interest) ? 'default' : 'outline'"
          type="button"
          :aria-pressed="picked.includes(interest)"
          :data-last="picked.at(-1) === interest"
          @click="pressed = toggled(picked, interest)"
        >
          {{ interest }}
        </Button>
      </div>
    </div>
    <div class="clubs-found">
      <TransitionGroup
        name="club"
        tag="ul"
        class="clubs-list"
      >
        <li
          v-for="club in shown"
          :key="club.id"
          class="club marker-panel marker-panel--white"
          tabindex="-1"
        >
          <img
            :src="drawings[clubPicture(club)]"
            alt=""
            width="74"
            height="69"
            loading="lazy"
          />
          <div>
            <h3 class="club-name">{{ club.name }}</h3>
            <p
              v-for="time in club.times"
              :key="time"
              class="club-time"
            >
              {{ time }}
            </p>
            <p
              v-if="club.description"
              class="club-text"
            >
              {{ club.description }}
            </p>
            <p
              v-if="clubInterests(club).length"
              class="club-interests"
            >
              {{ clubInterests(club).join(', ') }}
            </p>
          </div>
        </li>
      </TransitionGroup>
      <Button
        v-if="matches.length > few"
        class="clubs-more"
        variant="outline"
        type="button"
        :aria-expanded="isOpen"
        @click="toggleAll"
      >
        {{
          isOpen
            ? 'Tampilkan lebih sedikit'
            : `Tampilkan semua (${matches.length - few} lagi)`
        }}
      </Button>
    </div>
    <ChoiceArrow
      :choice="picked.join()"
      from=".marker-chip[data-last='true']"
      to=".club"
    />
  </section>
</template>
