// @vitest-environment happy-dom
import { createFakeIndexedDb } from '@/features/presence/kiosk/testing/fakeIndexedDb'
import { testEveryPage } from '@mts241alikhlash/platform/app/testing'
import { vi } from 'vitest'
import router from './router'

vi.stubGlobal('indexedDB', createFakeIndexedDb())

testEveryPage(router, {
  toastIsEnough: ['/staff/create', '/salary/employee-salaries'],
})
