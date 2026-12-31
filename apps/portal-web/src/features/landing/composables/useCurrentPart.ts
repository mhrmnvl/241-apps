import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRoute } from 'vue-router'
import {
  EXPLORE_PAGES,
  LANDING_SECTIONS,
  type LandingSectionLink,
} from '../data/landingSections'

const READING_LINE = 0.35

export function useCurrentPart() {
  const route = useRoute()
  const isPastHeader = ref(false)
  const parts = ref<LandingSectionLink[]>([])
  const currentId = ref('')
  const pageName = ref('')
  let sections: MutationObserver | undefined

  function update() {
    const header = document.querySelector('.landing-header')
    isPastHeader.value = !!header && header.getBoundingClientRect().bottom <= 0

    pageName.value =
      document.querySelector('#main-content h1')?.textContent?.trim() ||
      route.meta.title ||
      ''

    const category = EXPLORE_PAGES.find(({ path }) => path === route.path)
    if (category) {
      parts.value = EXPLORE_PAGES
      currentId.value = category.id
      return
    }

    const found = LANDING_SECTIONS.flatMap((part) => {
      const element =
        part.path === route.path && document.getElementById(part.id)
      return element ? [{ part, top: element.getBoundingClientRect().top }] : []
    })
    const ids = found.map(({ part }) => part.id).join()
    if (ids !== parts.value.map(({ id }) => id).join()) {
      parts.value = found.map(({ part }) => part)
    }

    const line = window.innerHeight * READING_LINE
    const passed = found.filter(({ top }) => top <= line)
    const isAtEnd =
      window.scrollY > 0 &&
      window.scrollY + window.innerHeight >=
        document.documentElement.scrollHeight - 1
    const current = isAtEnd ? found.at(-1) : (passed.at(-1) ?? found[0])
    currentId.value = current?.part.id ?? ''
  }

  onMounted(() => {
    update()
    window.addEventListener('scroll', update, { passive: true })
    window.addEventListener('resize', update)
    const main =
      document.querySelector('#main-content') ??
      document.querySelector('.landing-home-canvas')
    if (main) {
      sections = new MutationObserver(update)
      sections.observe(main, {
        childList: true,
        subtree: true,
        attributes: true,
        attributeFilter: ['id'],
      })
    }
  })
  watch(() => route.path, update, { flush: 'post' })
  onBeforeUnmount(() => {
    window.removeEventListener('scroll', update)
    window.removeEventListener('resize', update)
    sections?.disconnect()
  })

  return { currentId, isPastHeader, pageName, parts, update }
}
