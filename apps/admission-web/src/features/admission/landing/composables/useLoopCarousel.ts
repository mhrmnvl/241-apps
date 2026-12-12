import type { ComponentPublicInstance } from 'vue'
import { onBeforeUnmount, onMounted, ref } from 'vue'

const INTERACTION_EVENTS = ['pointerdown', 'wheel', 'touchstart', 'keydown']

export function useLoopCarousel(count: number) {
  const copies = count > 1 ? 3 : 1
  const track = ref<HTMLElement | null>(null)
  const current = ref(0)
  let settleTimer: ReturnType<typeof setTimeout> | undefined
  let observer: ResizeObserver | undefined
  let interacted = false

  function step(el: HTMLElement): number {
    const first = el.children[0]
    const second = el.children[1]
    if (!(first instanceof HTMLElement)) return 1
    if (second instanceof HTMLElement) {
      return Math.max(second.offsetLeft - first.offsetLeft, 1)
    }
    return Math.max(first.offsetWidth, 1)
  }

  function position(el: HTMLElement): number {
    return Math.round(el.scrollLeft / step(el))
  }

  function wrap(index: number): number {
    if (count <= 0) return 0
    return ((index % count) + count) % count
  }

  function recenter(): void {
    const el = track.value
    if (!el || copies === 1) return
    const index = position(el)
    if (index >= count && index < count * 2) return
    el.scrollLeft = (wrap(index) + count) * step(el)
  }

  function onScroll(): void {
    const el = track.value
    if (!el) return
    current.value = wrap(position(el))
    clearTimeout(settleTimer)
    settleTimer = setTimeout(recenter, 120)
  }

  function scrollToIndex(index: number): void {
    const el = track.value
    if (!el) return
    interacted = true
    const smooth =
      typeof window !== 'undefined' &&
      !window.matchMedia('(prefers-reduced-motion: reduce)').matches
    el.scrollTo({
      left: Math.max(index, 0) * step(el),
      behavior: smooth ? 'smooth' : 'auto',
    })
  }

  function go(direction: number): void {
    const el = track.value
    if (!el) return
    scrollToIndex(position(el) + direction)
  }

  function goTo(index: number): void {
    const el = track.value
    if (!el) return
    scrollToIndex(position(el) + (index - current.value))
  }

  function loop<T extends object>(items: T[]): (T & { copy: number })[] {
    return Array.from({ length: copies }, (_, copy) =>
      items.map((item) => ({ ...item, copy })),
    ).flat()
  }

  function markInteracted(): void {
    interacted = true
  }

  function center(): void {
    const el = track.value
    if (el && copies > 1) el.scrollLeft = count * step(el)
  }

  onMounted(() => {
    const el = track.value
    if (!el || copies === 1) return
    center()
    for (const type of INTERACTION_EVENTS) {
      el.addEventListener(type, markInteracted, { passive: true })
    }
    if (typeof ResizeObserver !== 'undefined') {
      observer = new ResizeObserver(() => {
        if (!interacted) center()
      })
      observer.observe(el)
    }
  })

  onBeforeUnmount(() => {
    clearTimeout(settleTimer)
    observer?.disconnect()
    const el = track.value
    if (el) {
      for (const type of INTERACTION_EVENTS) {
        el.removeEventListener(type, markInteracted)
      }
    }
  })

  function bindTrack(node: Element | ComponentPublicInstance | null): void {
    track.value = node instanceof HTMLElement ? node : null
  }

  return {
    bindTrack,
    current,
    copies,
    middleCopy: copies > 1 ? 1 : 0,
    onScroll,
    go,
    goTo,
    loop,
  }
}
