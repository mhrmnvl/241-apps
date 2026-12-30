import fontUrl from '@/features/landing/fonts/poppins-400-latin.woff2'

const SVG_NAMESPACE = 'http://www.w3.org/2000/svg'

async function toDataUrl(url: string): Promise<string> {
  const blob = await (await fetch(url)).blob()
  return new Promise((resolve, reject) => {
    const reader = new FileReader()
    const fail = () => reject(new Error('The font could not be read'))
    reader.onload = () =>
      typeof reader.result === 'string' ? resolve(reader.result) : fail()
    reader.onerror = fail
    reader.readAsDataURL(blob)
  })
}

export async function saveDrawing(
  drawing: SVGSVGElement,
  fileName: string,
): Promise<void> {
  const { width, height } = drawing.viewBox.baseVal
  const copy = drawing.cloneNode(true) as SVGSVGElement
  copy.setAttribute('width', String(width))
  copy.setAttribute('height', String(height))
  const style = document.createElementNS(SVG_NAMESPACE, 'style')
  style.textContent = `@font-face{font-family:Poppins;font-weight:400;src:url(${await toDataUrl(fontUrl)})}`
  copy.prepend(style)

  const picture = new Image()
  picture.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(new XMLSerializer().serializeToString(copy))}`
  await picture.decode()

  const canvas = document.createElement('canvas')
  canvas.width = width
  canvas.height = height
  canvas.getContext('2d')?.drawImage(picture, 0, 0, width, height)
  const link = document.createElement('a')
  link.href = canvas.toDataURL('image/png')
  link.download = fileName
  link.click()
}
