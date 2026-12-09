import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import ts from "typescript";

const parserPath = path.resolve("src/utils/casBatchParser.ts");
const source = fs.readFileSync(parserPath, "utf8");
const transpiled = ts.transpileModule(source, {
  compilerOptions: {
    module: ts.ModuleKind.ESNext,
    target: ts.ScriptTarget.ES2022,
  },
}).outputText;

const modUrl = `data:text/javascript;base64,${Buffer.from(transpiled, "utf8").toString("base64")}`;
const { parseCasBatchText } = await import(modUrl);

// 1. User's exact real-world MSDS formula table (header-declared %(w/w), no % on data rows)
{
  const input = [
    "化学品名称\tCAS编号\t含量%（w/w）",
    "聚氨酯分散体\t9009-54-5\t30-40",
    "去离子水\t7732-18-5\t60-70",
    "三乙胺\t121-44-8\t0.5-2",
  ].join("\n");
  const res = parseCasBatchText(input, "ppm"); // Intentionally set fallback=ppm to verify header overrides it!
  assert.equal(res.mode, "tabular");
  assert.equal(res.detectedHeaderUnit, "%");
  assert.equal(res.skippedLines.length, 1);
  assert.equal(res.skippedLines[0].reason, "header");
  assert.equal(res.rows.length, 3);
  assert.deepEqual(res.rows[0], {
    cas_no: "9009-54-5",
    content_raw: "30-40",
    unit: "%",
    material_note: "聚氨酯分散体",
    source_line: 2,
    unit_source: "header",
  });
  assert.deepEqual(res.rows[1], {
    cas_no: "7732-18-5",
    content_raw: "60-70",
    unit: "%",
    material_note: "去离子水",
    source_line: 3,
    unit_source: "header",
  });
  assert.deepEqual(res.rows[2], {
    cas_no: "121-44-8",
    content_raw: "0.5-2",
    unit: "%",
    material_note: "三乙胺",
    source_line: 4,
    unit_source: "header",
  });
}

// 2. TSV with standalone unit column + leading sequence numbers + qualitative empty cell
{
  const input = [
    "序号\tCAS号\t含量\t单位\t原料/备注",
    "01\t7440-43-9\t150\tppm\t镉测试",
    "02\t335-67-1\t\tppm\tPFOA定性",
    "03\t7631-86-9\t<50\tmg/kg\t二氧化硅",
  ].join("\n");
  const res = parseCasBatchText(input, "%");
  assert.equal(res.rows.length, 3);
  assert.equal(res.rows[0].cas_no, "7440-43-9");
  assert.equal(res.rows[0].content_raw, "150");
  assert.equal(res.rows[0].unit, "ppm");
  assert.equal(res.rows[0].material_note, "镉测试");
  assert.equal(res.rows[1].cas_no, "335-67-1");
  assert.equal(res.rows[1].content_raw, null);
  assert.equal(res.rows[1].material_note, "PFOA定性");
  assert.equal(res.rows[2].cas_no, "7631-86-9");
  assert.equal(res.rows[2].content_raw, "<50");
  assert.equal(res.rows[2].unit, "mg/kg");
}

// 3. Header with ppm / mg/kg unit inheritance + EC number column ignored as concentration
{
  const input = [
    "Material | EC No | CAS No. | Concentration (mg/kg)",
    "---|---:|---|---",
    "Lead | 231-100-4 | 7439-92-1 | ≤100",
    "DEHP | 204-211-0 | 117-81-7 | 600",
  ].join("\n");
  const res = parseCasBatchText(input, "%");
  assert.equal(res.detectedHeaderUnit, "mg/kg");
  assert.equal(res.rows.length, 2);
  assert.equal(res.rows[0].content_raw, "<=100");
  assert.equal(res.rows[0].unit, "mg/kg");
  assert.equal(res.rows[0].material_note, "Lead");
  assert.equal(res.rows[1].content_raw, "600");
  assert.equal(res.rows[1].unit, "mg/kg");
}

// 4. Unstructured free-text mixed Chinese/English, full-width, range tilde/Chinese, glued units, multi-CAS line
{
  const input = [
    "说明：以下为客户来料成分",
    "1. 铅 7439-92-1 0.05-0.15%（颜料）",
    "DEHP, CAS: 117-81-7, 600ppm; 镉 CAS No. 7440-43-9 150ppm",
    "２．2-丁氧基乙醇 111-76-2 ５～１０％",
    "1,2-二氯乙烷 107-06-2",
    "苯并[a]芘 50 - 32 - 8 <2 mg/kg",
    "1234-56-9 10%",
    "商业机密成分（未提供CAS） 5%",
  ].join("\n");
  const res = parseCasBatchText(input, "%");
  assert.equal(res.skippedLines.length, 2);
  assert.equal(res.rows.length, 7);

  assert.equal(res.rows[0].cas_no, "7439-92-1");
  assert.equal(res.rows[0].content_raw, "0.05-0.15");
  assert.equal(res.rows[0].unit, "%");
  assert.equal(res.rows[0].material_note, "铅（颜料）");

  assert.equal(res.rows[1].cas_no, "117-81-7");
  assert.equal(res.rows[1].content_raw, "600");
  assert.equal(res.rows[1].unit, "ppm");

  assert.equal(res.rows[2].cas_no, "7440-43-9");
  assert.equal(res.rows[2].content_raw, "150");
  assert.equal(res.rows[2].unit, "ppm");

  // IUPAC leading number "2-丁氧基乙醇" must NOT be mistaken as concentration; full-width ５～１０％ -> 5-10 %
  assert.equal(res.rows[3].cas_no, "111-76-2");
  assert.equal(res.rows[3].content_raw, "5-10");
  assert.equal(res.rows[3].unit, "%");
  assert.equal(res.rows[3].material_note, "2-丁氧基乙醇");

  // IUPAC "1,2-二氯乙烷" with no concentration -> qualitative (null)
  assert.equal(res.rows[4].cas_no, "107-06-2");
  assert.equal(res.rows[4].content_raw, null);
  assert.equal(res.rows[4].material_note, "1,2-二氯乙烷");

  // Spaced CAS "50 - 32 - 8" -> "50-32-8"
  assert.equal(res.rows[5].cas_no, "50-32-8");
  assert.equal(res.rows[5].content_raw, "<2");
  assert.equal(res.rows[5].unit, "mg/kg");

  // Invalid check-digit CAS preserved for L2 validator red-flagging
  assert.equal(res.rows[6].cas_no, "1234-56-9");
  assert.equal(res.rows[6].content_raw, "10");
  assert.equal(res.rows[6].unit, "%");
}

// 5. CSV with quoted chemical names containing commas & tolerance ±
{
  const input = [
    '"Chemical Name",CAS,Content',
    '"1,2-Benzenedicarboxylic acid, bis(2-ethylhexyl) ester",117-81-7,10±2%',
    '"Water",7732-18-5,Balance',
  ].join("\n");
  const res = parseCasBatchText(input, "%");
  assert.equal(res.rows.length, 2);
  assert.equal(res.rows[0].cas_no, "117-81-7");
  assert.equal(res.rows[0].content_raw, "10±2");
  assert.equal(res.rows[0].unit, "%");
  assert.equal(res.rows[0].material_note, "1,2-Benzenedicarboxylic acid, bis(2-ethylhexyl) ester");
  assert.equal(res.rows[1].cas_no, "7732-18-5");
  assert.equal(res.rows[1].content_raw, null);
  assert.equal(res.rows[1].material_note, "Water");
}

// 6. Real-world free-text notes with wrapped CAS parens and concentration introducers (no middle dot or broken parens)
{
  const input = [
    "聚丙烯酸树脂 CAS: 9003-01-4 占比 35%（非受控）",
    "去离子水(7732-18-5) 余量约 60%",
    "防腐剂MIT 2682-20-4 含量 0.004%（等于 40 ppm，测欧盟 BPR/CLP）",
    "颜料含铅 7439-92-1 <= 110 ppm（测中东/非洲 90 ppm 临界超标）",
    "增塑剂 DEHP 117-81-7，0.05-0.12%（区间跨越 1000 ppm 测风险提示 + 加州65具体安全港）",
  ].join("\n");
  const res = parseCasBatchText(input, "%");
  assert.equal(res.rows.length, 5);
  assert.equal(res.rows[0].material_note, "聚丙烯酸树脂（非受控）");
  assert.equal(res.rows[1].material_note, "去离子水");
  assert.equal(res.rows[2].material_note, "防腐剂MIT（等于 40 ppm,测欧盟 BPR/CLP）");
  assert.equal(res.rows[3].material_note, "颜料含铅（测中东/非洲 90 ppm 临界超标）");
  assert.equal(res.rows[4].material_note, "增塑剂 DEHP（区间跨越 1000 ppm 测风险提示 + 加州65具体安全港）");
  for (const row of res.rows) {
    assert.ok(!row.material_note?.includes("·"), `unexpected middle dot in: ${row.material_note}`);
  }
}

// 7. Word/PDF SDS merged-cell multiline column-block paste (with trade-secret first row)
{
  const input =
    "羟基丙烯酸酯聚合物\n水\n丙二醇丁醚\nN,N二甲基乙醇胺\t商业机密\n7732-18-5\n5131-66-8\n108-01-0\n\n\t＞40\n＞40\n5-10\n0.5-2";
  const res = parseCasBatchText(input, "%");
  assert.equal(res.rows.length, 3);
  assert.equal(res.skippedLines.length, 1);
  assert.equal(res.rows[0].cas_no, "7732-18-5");
  assert.equal(res.rows[0].content_raw, ">40");
  assert.equal(res.rows[0].unit, "%");
  assert.equal(res.rows[0].material_note, "水");
  assert.equal(res.rows[1].cas_no, "5131-66-8");
  assert.equal(res.rows[1].content_raw, "5-10");
  assert.equal(res.rows[1].material_note, "丙二醇丁醚");
  assert.equal(res.rows[2].cas_no, "108-01-0");
  assert.equal(res.rows[2].content_raw, "0.5-2");
  assert.equal(res.rows[2].material_note, "N,N二甲基乙醇胺");
}

// 8. Excel quoted multiline cells
{
  const input = '"水\n三乙胺"\t"7732-18-5\n121-44-8"\t"60-70\n0.5-2"';
  const res = parseCasBatchText(input, "%");
  assert.equal(res.rows.length, 2);
  assert.equal(res.rows[0].cas_no, "7732-18-5");
  assert.equal(res.rows[0].content_raw, "60-70");
  assert.equal(res.rows[0].material_note, "水");
  assert.equal(res.rows[1].cas_no, "121-44-8");
  assert.equal(res.rows[1].content_raw, "0.5-2");
  assert.equal(res.rows[1].material_note, "三乙胺");
}

console.log("PASS: All casBatchParser assertions passed cleanly.");
