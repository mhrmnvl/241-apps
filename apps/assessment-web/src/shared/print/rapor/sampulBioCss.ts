export const RAPOR_SAMPUL_BIO_CSS = `
    .sampul-frame { box-sizing: border-box; height: 273mm; margin-top: 3mm; border: 0.9mm solid #1d3a7a; padding: 1.6mm; }
    .sampul-inner { box-sizing: border-box; height: 100%; border: 0.5mm solid #a89a62; display: flex; flex-direction: column; align-items: center; justify-content: space-between; padding: 22mm 16mm 18mm; text-align: center; }
    .sampul-title { font-size: 26pt; font-weight: bold; letter-spacing: 1.5px; color: #1d3a7a; }
    .sampul-sub { font-size: 15pt; letter-spacing: 6px; margin-top: 4px; color: #a89a62; font-weight: bold; }
    .sampul-rule { margin: 10px auto 0; width: 70mm; border-top: 0.45mm solid #a89a62; position: relative; height: 0; }
    .sampul-rule span { position: absolute; left: 50%; top: -1.6mm; width: 3mm; height: 3mm; margin-left: -1.5mm; background: #1d3a7a; border: 0.35mm solid #a89a62; transform: rotate(45deg); }
    .sampul-rule-bottom { margin: 0 auto 7mm; }
    .sampul-logo { height: 84mm; width: auto; }
    .sampul-student { width: 100%; }
    .sampul-label { font-size: 9pt; letter-spacing: 1px; text-transform: uppercase; color: #a89a62; font-weight: bold; }
    .sampul-name { font-size: 20pt; font-weight: bold; margin: 5px auto 10px; padding: 10.5px 8mm 3.5px; border-top: 0.5mm solid #a89a62; border-bottom: 0.5mm solid #a89a62; color: #1d3a7a; display: inline-block; min-width: 110mm; }
    .sampul-ids { display: flex; justify-content: center; width: 110mm; margin: 0 auto; }
    .sampul-ids .sampul-field { flex: 1; padding: 1.83mm 0 0.17mm; }
    .sampul-ids .sampul-field + .sampul-field { border-left: 0.45mm solid #a89a62; }
    .sampul-ids .sampul-value { font-size: 14pt; letter-spacing: 2px; margin-top: 4px; color: #1d3a7a; }
    .sampul-field { text-align: center; }
    .sampul-value { font-size: 13pt; font-weight: bold; margin-top: 2px; }
    .sampul-school { width: 100%; }
    .sampul-school-name { font-size: 11pt; font-weight: bold; letter-spacing: 1px; color: #1d3a7a; line-height: 1.4; }
    .sampul-address { font-size: 9.5pt; letter-spacing: 0.4px; color: #1d3a7a; line-height: 1.45; }
    .bio-page { font-size: 10pt; line-height: 1.3; }
    .bio-page .nilai-title { font-size: 11pt; margin: 10px 0 8px; }
    .bio { table-layout: fixed; width: calc(100% - 8mm); margin-left: 8mm; border-collapse: collapse; }
    .bio td { padding: 3px 0; vertical-align: top; text-align: left; }
    .bio td.col { text-align: center; }
    .bio td.lbl.sub { padding-left: 6mm; }
    .bio-sign { display: flex; align-items: flex-start; gap: 16mm; margin-top: 14mm; padding-left: 44mm; }
    .photo { width: 28mm; height: 38mm; border: 0.35mm solid #000; display: flex; align-items: center; justify-content: center; text-align: center; font-size: 8pt; }
    .bio-sign-text { margin-left: 0; }
    .bio-gap { height: 18mm; }
    table { width: 100%; border-collapse: collapse; }
    .header td { padding: 2px 4px; }
    .grid th, .grid td { border: 1px solid #000; padding: 4px; vertical-align: top; }
    .grid th { background: #eee; text-align: center; }
    .grid.small td, .grid.small th { padding: 3px; }
    .grid.narrow { width: 50%; }
    .parent { font-weight: bold; }
    .center { text-align: center; }
    .right { text-align: right; }
    .bold { font-weight: bold; }
    .note { border: 0.35mm solid #000; box-sizing: border-box; width: calc(100% - 0.4mm); padding: 6px; min-height: 40px; }
    .signatures td { width: 33%; text-align: center; padding-top: 10px; vertical-align: top; }
    .place { text-align: right; margin-top: 10px; }
`
