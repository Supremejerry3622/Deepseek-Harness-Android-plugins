# AGY Office Studio — Document Quality Rules

When creating, editing or auditing Office documents (`.docx`, `.xlsx`, `.pptx`, `.pdf`) with `agy-office-studio`, always apply these rules:

1. **Use the native Rust MCP tools (`docx_create`, `docx_audit`, `docx_normalize`, `xlsx_create`, `pptx_create`, `pptx_edit_template`, `pdf_export`)** instead of improvising heavy Python scripts on Android.
2. **Human, professional aesthetics (zero artificial AI look):**
   - In academic documents (`apa7`, `apa7_a4`, `ieee`, `vancouver`), always use white **APA Format 7** tables (only black horizontal lines at the top, below the header and at the bottom, no vertical borders and no dark navy headers).
   - Write titles and notes (`Note.`) concisely and naturally, without changelog-style language (*"includes...", "updated with...", "separated from..."*) and without overusing parentheses or unnecessary jargon.
   - If the user supplies an **institutional `.pptx` template** (university or company), use **`pptx_edit_template`** to keep headers, crests, colors and unmodified slides intact; never cover crests or add unrequested slides.
3. **Mandatory pagination integrity in Word:**
   - Every `Figure N` and `Table N` must carry `keepNext` on the caption, italic (non-bold) subtitle and image/table so they are never split across pages.
   - Every table must carry `tblHeader` (repeatable header) and `cantSplit` on each row.
4. **Real formulas in Excel:**
   - Never write static calculated results when a formula belongs there (`=SUM(...)`, `=AVERAGE(...)`, `=IF(...)`, `=B2*C2`).
5. **Mandatory audit before delivery:**
   - Always run `docx_audit` (or `pptx_read_audit`) on the final file before reporting delivery to the user, and fix any finding about page size (Letter/A4), margins, mixed fonts or numbering.
