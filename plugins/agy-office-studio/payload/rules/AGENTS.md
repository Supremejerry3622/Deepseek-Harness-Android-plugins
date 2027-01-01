# AGY Office Studio — Reglas de Calidad Documental

Al crear, editar o auditar documentos de Office (`.docx`, `.xlsx`, `.pptx`, `.pdf`) con `agy-office-studio`, aplica siempre estas reglas:

1. **Usa las herramientas MCP nativas en Rust (`docx_create`, `docx_audit`, `docx_normalize`, `xlsx_create`, `pptx_create`, `pptx_edit_template`, `pdf_export`)** en lugar de improvisar scripts de Python pesados en Android.
2. **Estética humana y profesional (cero aspecto artificial de IA):**
   - En documentos académicos (`apa7`, `apa7_a4`, `ieee`, `vancouver`), usa siempre tablas blancas **APA Formato 7** (solo líneas horizontales negras superior, bajo encabezado e inferior, sin bordes verticales ni encabezados azul marino oscuros).
   - Redacta títulos y notas (`Nota.`) de forma concisa y natural, sin lenguaje de registro de cambios (*"incluye...", "actualizado con...", "separado de..."*) ni abuso de paréntesis o tecnicismos innecesarios.
   - Si el usuario entrega una **plantilla institucional `.pptx`** (universidad o empresa), usa **`pptx_edit_template`** para conservar intactos los encabezados, escudos, colores y diapositivas no modificadas; jamás tapes escudos ni agregues diapositivas no solicitadas.
3. **Integridad de paginación obligatoria en Word:**
   - Toda `Figura N` y `Tabla N` debe llevar `keepNext` en título, subtítulo en cursiva (sin negrita) e imagen/tabla para que jamás se partan en hojas distintas.
   - Toda tabla debe llevar `tblHeader` (encabezado repetible) y `cantSplit` en cada fila.
4. **Fórmulas reales en Excel:**
   - Jamás escribas resultados calculados estáticos cuando corresponda una fórmula (`=SUM(...)`, `=AVERAGE(...)`, `=IF(...)`, `=B2*C2`).
5. **Auditoría obligatoria antes de entregar:**
   - Ejecuta siempre `docx_audit` (o `pptx_read_audit`) sobre el archivo final antes de reportar la entrega al usuario y corrige cualquier hallazgo de hoja (Carta/A4), márgenes, fuentes mezcladas o numeración.
