// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { defineComponent, h } from 'vue'
import { RouterView, createMemoryHistory, createRouter } from 'vue-router'
import { afterEach, describe, expect, it } from 'vitest'
import { UnsavedChangesDialog } from './index'

async function openForm(isDirty: () => boolean) {
  const form = defineComponent({
    render: () => h('main', h(UnsavedChangesDialog, { isDirty })),
  })
  const list = defineComponent({ render: () => h('main', 'Daftar') })
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: form },
      { path: '/list', component: list },
    ],
  })
  await router.push('/')
  mount(RouterView, { global: { plugins: [router] }, attachTo: document.body })
  await flushPromises()
  return router
}

function clickButton(label: string) {
  const buttons = [...document.querySelectorAll('button')]
  buttons.find((button) => button.textContent.trim() === label)?.click()
}

describe('UnsavedChangesDialog', () => {
  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('lets a saved form go without a question', async () => {
    const router = await openForm(() => false)
    await router.push('/list')
    expect(router.currentRoute.value.path).toBe('/list')
  })

  it.each([
    ['Tetap di Halaman', '/'],
    ['Tinggalkan', '/list'],
  ])('answers "%s" and ends on %s', async (label, path) => {
    const router = await openForm(() => true)
    const navigation = router.push('/list')
    await flushPromises()
    expect(document.body.textContent).toContain(
      'Ada perubahan yang belum disimpan.',
    )
    expect(router.currentRoute.value.path).toBe('/')
    clickButton(label)
    await navigation
    expect(router.currentRoute.value.path).toBe(path)
  })
})
