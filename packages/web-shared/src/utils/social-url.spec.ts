import { describe, expect, it } from 'vitest'
import { buildSocialUrl } from './social-url'

describe('buildSocialUrl', () => {
  it.each([
    [
      'https://www.instagram.com/',
      'mts241',
      'https://www.instagram.com/mts241',
    ],
    [
      'https://www.instagram.com',
      '@mts241',
      'https://www.instagram.com/mts241',
    ],
    ['https://www.youtube.com/@', 'mts241', 'https://www.youtube.com/@mts241'],
  ])('joins %s and %s', (base, username, url) => {
    expect(buildSocialUrl(base, username)).toBe(url)
  })

  it.each([
    ['https://www.instagram.com/', ' '],
    ['', 'mts241'],
    ['javascript:alert(1)//', 'mts241'],
  ])('gives no link for %j and %j', (base, username) => {
    expect(buildSocialUrl(base, username)).toBeNull()
  })
})
