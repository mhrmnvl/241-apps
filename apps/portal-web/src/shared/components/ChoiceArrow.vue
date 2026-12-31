<script setup lang="ts">
import {
  nextTick,
  onBeforeUnmount,
  onMounted,
  ref,
  shallowRef,
  useTemplateRef,
  watch,
} from 'vue'
import { findArrow, type Arrow, type ArrowScene } from '../utils/arrowPath'
import { atRest, partOf, readScene, reveal } from '../utils/arrowScene'
import { askTurn, leaveTurn } from '../utils/arrowTurns'

const NEAR_ROOM = '100% 0px'

const props = defineProps<{
  choice: string | number | null | undefined
  from: string
  to: string
}>()

const drawing = useTemplateRef<SVGSVGElement>('drawing')
const arrow = shallowRef<Arrow | null>(null)
const drawn = ref(0)
let sizes: ResizeObserver | undefined
let screen: IntersectionObserver | undefined
let scene: ArrowScene | null = null
let isNear = false
let isStale = true
let isChanged = true

function visible(part: Element, selector: string): Element[] {
  return [...part.querySelectorAll(selector)].filter((element) => {
    const { width, height } = element.getBoundingClientRect()
    return width > 0 && height > 0
  })
}

function options(part: Element): Element[] {
  const everyOption = props.from.replace(/=[^\]]*\]/g, ']')
  return [...part.querySelectorAll(everyOption)]
}

function read() {
  const svg = drawing.value
  const part = svg && partOf(svg)
  if (!part || document.fonts?.status === 'loading') return
  isStale = false
  const [chosen] = isChanged ? visible(part, props.from) : []
  if (chosen) reveal(chosen)
  isChanged = false
  scene = atRest(part, () => {
    const [option] = visible(part, props.from)
    const results = visible(part, props.to)
    return option && results.length > 0
      ? readScene(svg, option, results, options(part))
      : null
  })
  askTurn(draw)
}

function draw() {
  arrow.value = scene && findArrow(scene)
}

function ask() {
  isStale = true
  if (isNear) askTurn(read)
}

function follow() {
  const part = drawing.value && partOf(drawing.value)
  if (!part || !sizes) return
  sizes.disconnect()
  for (const element of [
    part,
    ...part.querySelectorAll(props.from),
    ...part.querySelectorAll(props.to),
  ]) {
    sizes.observe(element)
  }
}

function comeNear(isIntersecting: boolean) {
  isNear = isIntersecting
  if (isNear && isStale) askTurn(read)
}

onMounted(() => {
  const part = drawing.value && partOf(drawing.value)
  if (!part) return
  part.addEventListener('scrollend', ask, true)
  document.fonts?.addEventListener('loadingdone', ask)
  sizes = new ResizeObserver(ask)
  follow()
  if (typeof IntersectionObserver === 'undefined') {
    comeNear(true)
    return
  }
  screen = new IntersectionObserver(
    (entries) => comeNear(entries.at(-1)?.isIntersecting ?? false),
    { rootMargin: NEAR_ROOM },
  )
  screen.observe(part)
})
onBeforeUnmount(() => {
  sizes?.disconnect()
  screen?.disconnect()
  leaveTurn(read)
  leaveTurn(draw)
  document.fonts?.removeEventListener('loadingdone', ask)
  const part = drawing.value && partOf(drawing.value)
  part?.removeEventListener('scrollend', ask, true)
})
watch(
  () => [props.choice, props.from, props.to],
  async () => {
    await nextTick()
    drawn.value += 1
    isChanged = true
    ask()
    follow()
  },
)
</script>

<template>
  <svg
    ref="drawing"
    class="choice-arrow"
    :class="{
      'choice-arrow--new': drawn > 0,
      'choice-arrow--again': drawn % 2 === 0,
    }"
    aria-hidden="true"
  >
    <path
      :class="{ 'choice-arrow-line': arrow }"
      :d="arrow?.line"
      pathLength="1"
    />
    <path
      :class="{ 'choice-arrow-head': arrow }"
      :d="arrow?.head"
    />
    <path
      :class="{ 'choice-arrow-bracket': arrow?.bracket }"
      :d="arrow?.bracket"
    />
  </svg>
</template>
