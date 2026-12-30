// @vitest-environment happy-dom
import { DOMWrapper, enableAutoUnmount, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { nextTick } from 'vue'
import { buttonNamed } from '@/test/buttonNamed'
import AlbumLightboxModal from './AlbumLightboxModal.vue'

const photos = ['a', 'b', 'c'].map((id, displayOrder) => ({
  id,
  displayOrder,
  imageUrl: `/${id}.webp`,
  altText: id,
  caption: null,
}))

enableAutoUnmount(afterEach)

const page = new DOMWrapper(document.body)
const press = (name: string) => buttonNamed(page, name).trigger('click')
const shownPhoto = () => page.get('img').attributes('alt')

async function open(activeIndex: number) {
  const wrapper = mount(AlbumLightboxModal, {
    props: {
      photos,
      activeIndex,
      'onUpdate:activeIndex': (index: number | null) =>
        wrapper.setProps({ activeIndex: index }),
    },
  })
  await nextTick()
  await nextTick()
  return wrapper
}

async function wait(ms: number) {
  vi.advanceTimersByTime(ms)
  await nextTick()
  await nextTick()
}

describe('AlbumLightboxModal slideshow', () => {
  beforeEach(() => {
    vi.useFakeTimers()
  })

  afterEach(() => {
    vi.useRealTimers()
  })

  it('goes to the last photo and stops there', async () => {
    await open(0)
    await press('Putar otomatis')
    await wait(4000)
    expect(shownPhoto()).toBe('b')
    await wait(4000)
    expect(shownPhoto()).toBe('c')
    expect(page.text()).not.toContain('Jeda')
    expect(vi.getTimerCount()).toBe(0)
  })

  it('starts again from the first photo at the end', async () => {
    await open(2)
    await press('Putar otomatis')
    expect(shownPhoto()).toBe('a')
  })

  it('stops when the viewer closes or the photo is chosen by hand', async () => {
    const wrapper = await open(0)
    await press('Putar otomatis')
    await press('Foto berikutnya')
    await wait(8000)
    expect(shownPhoto()).toBe('b')
    await press('Putar otomatis')
    await press('Close')
    await wait(4000)
    expect(page.find('img').exists()).toBe(false)
    await wrapper.setProps({ activeIndex: 0 })
    await wait(8000)
    expect(shownPhoto()).toBe('a')
  })
})
