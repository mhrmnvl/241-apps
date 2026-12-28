// @vitest-environment happy-dom
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { configureAuth } from '../config'
import { googleSignIn } from './googleSignIn'

const assign = vi.fn()

beforeEach(() => {
  window.sessionStorage.clear()
  configureAuth({ homeRoute: '/home' })
  vi.spyOn(window, 'location', 'get').mockReturnValue({
    ...window.location,
    origin: 'https://ppdb.test',
    assign,
  })
})

afterEach(() => {
  vi.restoreAllMocks()
  assign.mockClear()
})

it('goes to Google and remembers the requested page once', () => {
  googleSignIn.start({ redirect: '/registration/form' })

  expect(assign).toHaveBeenCalledExactlyOnceWith(
    expect.stringContaining(
      '/auth/google?redirect=https%3A%2F%2Fppdb.test',
    ) as string,
  )
  expect(googleSignIn.takeTarget()).toBe('/registration/form')
  expect(googleSignIn.takeTarget()).toBe('/home')
})

it('forgets the page of an earlier attempt', () => {
  googleSignIn.start({ redirect: '/registration/form' })
  googleSignIn.start({})

  expect(googleSignIn.takeTarget()).toBe('/home')
})

it.each(['https://evil.example', '//evil.example'])(
  'never leads to %s',
  (value) => {
    googleSignIn.start({ redirect: value })
    expect(googleSignIn.takeTarget()).toBe('/home')

    window.sessionStorage.setItem('google_target', value)
    expect(googleSignIn.takeTarget()).toBe('/home')
  },
)
