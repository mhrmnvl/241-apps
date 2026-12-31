// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createPinia } from 'pinia'
import { createMemoryHistory, createRouter, RouterView } from 'vue-router'
import { expect, it, vi } from 'vitest'
import { DatePicker } from '@mts241alikhlash/ui'
import { StepFormCard } from '@mts241alikhlash/platform/multi-step-form'
import { studentApi } from '../api/studentApi'
import StudentCreateView from './StudentCreateView.vue'

it('warns before leaving a student draft but redirects immediately after saving', async () => {
  const save = vi.spyOn(studentApi, 'createWithRelations').mockResolvedValue({
    id: 'student',
    userId: 'user',
    nis: '123',
    nisn: '1234567890',
    status: 'ACTIVE',
    enrollments: [],
    user: { id: 'user', isActive: true, username: '123' },
  })
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/student/new', component: StudentCreateView },
      { path: '/student', component: { template: '<p>Daftar siswa</p>' } },
    ],
  })
  await router.push('/student/new')
  const wrapper = mount(RouterView, {
    global: {
      plugins: [createPinia(), router, [VueQueryPlugin, { queryClient }]],
    },
  })
  try {
    await wrapper.get('input[name="name"]').setValue('Ayu')
    const leaving = router.push('/student')
    await flushPromises()
    const dialog = document.querySelector(
      '[role="alertdialog"], [role="dialog"]',
    )
    expect(dialog?.textContent).toContain('Tinggalkan halaman ini?')
    Array.from(dialog?.querySelectorAll('button') ?? [])
      .find((button) => button.textContent?.trim() === 'Batal')
      ?.click()
    await leaving
    expect(router.currentRoute.value.path).toBe('/student/new')
    for (const [name, value] of Object.entries({
      nik: '1234567890123456',
      birthPlace: 'Bandung',
      nis: '123',
      nisn: '1234567890',
    })) {
      await wrapper.get(`input[name="${name}"]`).setValue(value)
    }
    wrapper.getComponent(DatePicker).vm.$emit('update:modelValue', '2014-01-01')
    wrapper.getComponent(StepFormCard).vm.$emit('goToStep', 5)
    await flushPromises()
    const button = wrapper
      .findAll('button')
      .find((item) => item.text() === 'Simpan Siswa')!
    await button.trigger('click')
    await flushPromises()
    expect(save).toHaveBeenCalledWith(
      expect.objectContaining({ name: 'Ayu', nis: '123', nisn: '1234567890' }),
    )
    expect(router.currentRoute.value.path).toBe('/student')
    expect(document.body.textContent).not.toContain('Tinggalkan halaman ini?')
  } finally {
    wrapper.unmount()
    queryClient.clear()
    vi.restoreAllMocks()
  }
})
