// @vitest-environment happy-dom
import { describe, expect, it, vi } from 'vitest'
import { waitForPrintImages } from './printImages'

function makeImage(complete: boolean) {
  const img = document.createElement('img')
  Object.defineProperty(img, 'complete', {
    value: complete,
    configurable: true,
  })
  return img
}

function rootWith(images: HTMLImageElement[]): ParentNode {
  const container = document.createElement('div')
  const printOnly = document.createElement('div')
  printOnly.className = 'print-only'
  for (const image of images) printOnly.appendChild(image)
  container.appendChild(printOnly)
  return container
}

describe('waitForPrintImages', () => {
  it('returns at once when every image is already loaded', async () => {
    await expect(
      waitForPrintImages(rootWith([makeImage(true)])),
    ).resolves.toBeUndefined()
  })

  it('waits until the pending image finishes loading', async () => {
    const image = makeImage(false)
    const done = vi.fn()
    const waiting = waitForPrintImages(rootWith([image, makeImage(true)])).then(
      done,
    )

    await Promise.resolve()
    expect(done).not.toHaveBeenCalled()

    image.dispatchEvent(new Event('load'))
    await waiting
    expect(done).toHaveBeenCalled()
  })

  it('stops waiting for an image that fails to load', async () => {
    const image = makeImage(false)
    const waiting = waitForPrintImages(rootWith([image]))

    image.dispatchEvent(new Event('error'))
    await expect(waiting).resolves.toBeUndefined()
  })
})
