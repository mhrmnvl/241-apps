// @vitest-environment happy-dom
import { testEveryPage } from '@mts241alikhlash/platform/app/testing'
import router from './index'

testEveryPage(router, { toastIsEnough: ['/students', '/403'] })
