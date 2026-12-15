export const PRINT_SERIF_FONT_FAMILY =
  "'TeX Gyre Pagella', 'P052', 'Book Antiqua', 'Palatino Linotype', Palatino, serif"

export const PRINT_SERIF_FONT_FACE_CSS = `
    @font-face {
      font-family: 'TeX Gyre Pagella';
      src: url('/fonts/TeXGyrePagella-Regular.woff2') format('woff2');
      font-weight: 400;
      font-style: normal;
      font-display: block;
    }
    @font-face {
      font-family: 'TeX Gyre Pagella';
      src: url('/fonts/TeXGyrePagella-Bold.woff2') format('woff2');
      font-weight: 700;
      font-style: normal;
      font-display: block;
    }
    @font-face {
      font-family: 'TeX Gyre Pagella';
      src: url('/fonts/TeXGyrePagella-Italic.woff2') format('woff2');
      font-weight: 400;
      font-style: italic;
      font-display: block;
    }
    @font-face {
      font-family: 'TeX Gyre Pagella';
      src: url('/fonts/TeXGyrePagella-BoldItalic.woff2') format('woff2');
      font-weight: 700;
      font-style: italic;
      font-display: block;
    }
`
