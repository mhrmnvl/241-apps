import { describe, expect, it } from 'vitest'
import { readingMinutes } from './readingMinutes'

describe('readingMinutes', () => {
  it('counts the words, not the tags', () => {
    const body = `<p class="a b c">${'kata '.repeat(401)}</p>`
    expect(readingMinutes(body)).toBe(3)
    expect(readingMinutes('<p>satu</p><p>dua</p>'.repeat(200))).toBe(2)
  })

  it('says at least one minute', () => {
    expect(readingMinutes('')).toBe(1)
    expect(readingMinutes('<img src="x.jpg">')).toBe(1)
  })
})
