import bold from './fonts/TeXGyrePagella-Bold.woff2?url'
import boldItalic from './fonts/TeXGyrePagella-BoldItalic.woff2?url'
import italic from './fonts/TeXGyrePagella-Italic.woff2?url'
import regular from './fonts/TeXGyrePagella-Regular.woff2?url'

export const PRINT_SERIF_FONT_FAMILY =
  "'TeX Gyre Pagella', 'P052', 'Book Antiqua', 'Palatino Linotype', Palatino, serif"

const FACES = [
  { src: regular, weight: 400, style: 'normal' },
  { src: bold, weight: 700, style: 'normal' },
  { src: italic, weight: 400, style: 'italic' },
  { src: boldItalic, weight: 700, style: 'italic' },
]

const fontFace = (face: (typeof FACES)[number]) => `
    @font-face {
      font-family: 'TeX Gyre Pagella';
      src: url('${face.src}') format('woff2');
      font-weight: ${face.weight};
      font-style: ${face.style};
      font-display: block;
      ascent-override: 80%;
      descent-override: 20%;
      line-gap-override: 0%;
    }`

export const PRINT_SERIF_FONT_FACE_CSS = `${FACES.map(fontFace).join('')}
    :root { --print-serif-font: ${PRINT_SERIF_FONT_FAMILY}; }
`

export function installPrintFont(target: Document = document): void {
  if (target.head.querySelector('style[data-print-font]')) return
  const style = target.createElement('style')
  style.dataset.printFont = ''
  style.textContent = PRINT_SERIF_FONT_FACE_CSS
  target.head.append(style)
}
