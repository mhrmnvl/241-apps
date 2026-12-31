import { describe, expect, it } from 'vitest'
import { youtubeAddress, youtubeId } from './youtubeId'

const ID = 'dQw4w9WgXcQ'

describe('youtubeId', () => {
  it.each([
    youtubeAddress(ID),
    `https://m.youtube.com/watch?t=5&v=${ID}`,
    `https://youtu.be/${ID}?si=abc`,
    `youtube.com/shorts/${ID}`,
    `https://www.youtube.com/live/${ID}`,
    ` https://www.youtube-nocookie.com/embed/${ID} `,
  ])('finds the video in %s', (address) => {
    expect(youtubeId(address)).toBe(ID)
  })

  it.each([
    '',
    ID,
    `https://vimeo.com/${ID}`,
    `https://youtube.com.example.org/watch?v=${ID}`,
    `https://example.org/watch?v=${ID}`,
    `https://notyoutube.com/watch?v=${ID}`,
    `javascript:alert("youtube.com/watch?v=${ID}")`,
    'https://www.youtube.com/watch?v=short',
    'https://www.youtube.com/@madrasah',
  ])('refuses %s', (address) => {
    expect(youtubeId(address)).toBeNull()
  })
})
