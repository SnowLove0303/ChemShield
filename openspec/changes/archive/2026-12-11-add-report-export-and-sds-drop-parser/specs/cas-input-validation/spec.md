## ADDED Requirements

### Requirement: Drag-Drop & File-Picker SDS / Formula File Ingestion
The `CAS输入与核查报告` input workspace MUST support both native OS file drag-and-drop and toolbar file picking (`导入文件`) for `.pdf`, `.xlsx`, `.xls`, `.csv`, `.tsv`, `.docx`, `.doc`, `.txt`, and `.md` supplier SDS or BOM formula files—extracting structured tabular rows and coordinate-reconstructed PDF lines, filtering false-positive non-CAS identifiers via CAS check-digit verification, detecting image-only/scanned PDFs gracefully without hanging, and prompting to append (deduplicating or adding cleanly) or overwrite when existing CAS rows are already populated.

#### Scenario: Dropping a multi-format supplier SDS or Excel BOM onto the CAS input table
- **WHEN** a user drops or selects an `.xlsx`, `.docx`, `.doc`, GBK `.csv`, or text-layered `.pdf` SDS file containing valid CAS numbers and concentrations (e.g. `30-40%`, `>40%`, `500 ppm`) alongside dates or phone numbers
- **THEN** the parser extracts valid CAS rows with normalized concentrations, units, and concise material names into the input table, filters out non-CAS numbers via check-digit validation, reports transparent import counts, and prompts append vs overwrite if rows already exist.

#### Scenario: Dropping a scanned image-only PDF without embedded text
- **WHEN** a user drops a scanned PDF that contains pages but virtually no extractable text layer
- **THEN** the parser does not freeze or clear existing user rows, and displays a clear actionable notice advising text-layered SDS/Excel/Word files or OCR + batch paste.
