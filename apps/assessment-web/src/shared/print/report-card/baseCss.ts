import {
  PRINT_SERIF_FONT_FACE_CSS,
  PRINT_SERIF_FONT_FAMILY,
} from '@mts241alikhlash/web-shared/print/printFont'

export const REPORT_CARD_BASE_CSS = `
    ${PRINT_SERIF_FONT_FACE_CSS}
    :root { --report-font: ${PRINT_SERIF_FONT_FAMILY}; }
    @page { size: A4 portrait; margin: 0; }
    body { font-family: var(--report-font); font-size: 11pt; line-height: 1.3; color: #000; margin: 0; -webkit-print-color-adjust: exact; print-color-adjust: exact; }
    tr, .note, .grid.small { break-inside: avoid; }
    thead { display: table-header-group; }
    h3 { break-after: avoid; }
    .page { page-break-after: always; }
    .report { box-sizing: border-box; width: 210mm; height: 295mm; padding: 8mm 12mm; overflow: hidden; display: flow-root; position: relative; font-family: var(--report-font); font-size: 9pt; line-height: 1.25; }
    .kopblock { font-family: var(--report-font); font-size: 9pt; line-height: 1.25; }
    .kopblock * { font-family: var(--report-font); }
    .kop, .kop * { font-family: var(--report-font); }
    .kop { display: flex; align-items: center; gap: 12px; padding-bottom: 6px; border-bottom: 3px double #000; margin-bottom: 4px; }
    .kop img { height: 20mm; width: auto; margin-left: 6mm; display: block; }
    .kop > div { flex: 1; text-align: center; padding-right: 22.5mm; }
    .school { font-weight: bold; font-size: 14.5pt; line-height: 1.15; }
    .address { font-style: italic; font-size: 9pt; line-height: 1.25; }
    .school + .address { margin-top: 2px; }
    .identity { border-bottom: 3px double #000; margin-bottom: 8px; table-layout: fixed; }
    .identity td { padding: 2px 3px; vertical-align: top; }
    .identity .label { width: 24mm; }
    .identity .label2 { width: 24mm; }
    .identity td:nth-child(2), .identity td:nth-child(5) { width: 3mm; padding-left: 0; padding-right: 0; text-align: center; }
    .identity td:nth-child(3) { width: 50%; }
    .report-title { text-align: center; font-size: 11pt; margin: 6px 0; }
    .scores { box-sizing: border-box; width: calc(100% - 0.4mm); border-collapse: separate; border-spacing: 0; }
    .scores th, .scores td { border-right: 0.35mm solid #000; border-bottom: 0.35mm solid #000; padding: var(--row-top, 4.1px) 5px var(--row-bottom, 2.3px); }
    .scores thead tr:first-child th { border-top: 0.35mm solid #000; }
    .scores thead tr:first-child th:first-child, .scores tbody tr td:first-child:not(.indent), .scores tfoot tr td:first-child { border-left: 0.35mm solid #000; }
    .scores th { text-align: center; font-weight: normal; background: #f0f0f0; -webkit-print-color-adjust: exact; print-color-adjust: exact; }
    .scores tfoot td { background: #f7f7f7; -webkit-print-color-adjust: exact; print-color-adjust: exact; }
    .scores .score-col { width: 10%; }
    .scores .words-col { width: 24%; }
    .scores td.center:first-child { width: 6%; }
    .scores .merged { vertical-align: top; }
    .scores .indent { padding-left: 6px; }
    .scores .ln { display: flex; }
    .scores .lt { flex: none; width: 5mm; }
    .scores.report-scores, .scores.scores-table { table-layout: fixed; }
    .scores.report-scores th, .scores.report-scores td { padding: 2.4px 4px 0.6px; }
    .scores.report-scores tfoot td.summary-val { padding-left: 7.5mm; }
    .scores .cap { text-align: left; }
    .scores .no-col { width: 6%; }
    .scores.plain { margin-bottom: 4px; table-layout: fixed; }
    .scores .indent2 { padding-left: 18px; }
    .sign-date { text-align: right; margin: 10px 0 0; }
    .sign { margin-top: 10px; }
    .sign td { width: 40%; vertical-align: top; }
    .sign td:nth-child(2) { width: 20%; }
    .sign.three td, .sign.three td:nth-child(2) { width: 33.33%; }
    .sign.two td, .sign.two td:nth-child(2) { width: 50%; }
    .sign.one { margin-top: 10px; }
    .sign.one td { width: 100%; text-align: center; }
    .sign-box { display: inline-block; text-align: left; }
    .sign-line { display: inline-block; width: 55mm; border-bottom: 0.35mm solid #000; }
    .sign .left { text-align: center; padding-left: 0; }
    .sign .right { text-align: center; padding-left: 0; }
    .draft-mark { position: absolute; top: 38%; left: 0; right: 0; text-align: center; font-size: 150pt; font-weight: bold; letter-spacing: 12px; color: rgba(200, 0, 0, 0.13); transform: rotate(-30deg); pointer-events: none; z-index: 5; -webkit-print-color-adjust: exact; print-color-adjust: exact; }
    .report-footer { position: absolute; left: 12mm; right: 12mm; bottom: 8mm; display: flex; justify-content: space-between; font-size: 7pt; }
    .page:last-child { page-break-after: auto; }
    .title { text-align: center; font-size: 13pt; margin: 0 0 10px; }
    h3 { font-size: 10pt; margin: 12px 0 5px; }
    .blk { display: flow-root; }
    @media screen { body { background: #e5e7eb; padding: 12px 0; } .page { background: #fff; margin: 0 auto 12px; box-shadow: 0 1px 4px rgba(0, 0, 0, 0.15); } }
`
