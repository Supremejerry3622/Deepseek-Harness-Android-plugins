# AGY Office Studio (Rust ARM64)

Native **Android ARM64 Bionic** MCP Server & CLI engineered in **100% pure Rust** (zero Python, zero LibreOffice, zero C-FFI dependencies) to create, read, format, normalize, and audit the complete Microsoft Office suite directly on Android:

- **Word (`.docx`)**: Full creation with 6 built-in profiles (**APA 7 Carta**, **APA 7 A4**, **IEEE**, **Vancouver**, **Docente**, **Corporativo**), cover pages, automatic TOC fields, headings, inline `**bold**`/`*italic*`, real Word lists, pure-white **APA Formato 7** tables (`tblHeader` + `cantSplit`), embedded PNG/JPEG figures locked with `keepNext` + *`Nota.`*, hanging-indent references, plus full **typographic QA auditing (`docx_audit`)** and **automated repair (`docx_normalize`)**.
- **Excel (`.xlsx`)**: Multi-sheet workbooks with real Excel formulas (`=SUM`, `=AVERAGE`, `=IF`, arithmetic), currency/decimal/percent number formatting, frozen header panes, auto-filters, bold total rows, auto-fit column widths, and workbook reading.
- **PowerPoint (`.pptx`)**: Clean 16:9 deck creation (4 non-AI themes + pure-white APA tables + aspect-fit images), **surgical institutional template editing (`pptx_edit_template`)** that preserves 100% of university/corporate banners and logos, and deck auditing (`pptx_read_audit`).
- **PDF 1.4 (`pdf_export`)**: Zero-dependency pure-Rust PDF generator with Spanish WinAnsi accents, Carta/A4 margins, APA horizontal-rule tables, page numbers, and optional print-ready HTML preview.

## 12 Native Rust MCP Tools

`office_status` · `office_list_templates` · `docx_create` · `docx_read` · `docx_audit` · `docx_normalize` · `xlsx_create` · `xlsx_read` · `pptx_create` · `pptx_edit_template` · `pptx_read_audit` · `pdf_export`

## CLI Usage on Android

```sh
agy-office status
agy-office templates
agy-office audit-docx tesis.docx apa7
agy-office read-docx documento.docx
agy-office read-xlsx planilla.xlsx
agy-office audit-pptx defensa.pptx
```

Built for **Antigravity for Android** and compatible via MCP stdio (both `Content-Length` and NDJSON framing) with OpenCode, Claude Code, Codex, DeepSeek, and ZCode on Android ARM64.
