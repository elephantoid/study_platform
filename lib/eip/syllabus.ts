import "server-only";

import fs from "node:fs";
import path from "node:path";
import { parse } from "yaml";

/**
 * 출제기준 세부항목 이름과 "문항 → 세부항목" 대응(서버 전용). 약점 학습의 세부항목별 정답률에 쓴다.
 *
 * - 세부항목 이름: pipeline/manifests/exams/<standard>.json (CONTRACT §3.2, 웹 이미지에 실린다)
 * - 문항의 세부항목: 공개 content/questions 카드 frontmatter 의 syllabusRefs 앞 세 자리.
 *   API 응답(CardView)에는 syllabusRefs 가 없어 계약을 바꾸지 않고 파일에서 읽는다. 답 키는 읽지 않는다.
 *   비공개 오버레이 카드는 여기 없으므로 세부항목 없이(과목만) 집계된다.
 */

const ROOT = process.cwd();

type Manifest = {
  standard: string;
  subjects: { no: number; name: string; items: { no: number; name: string; details: { no: number; name: string }[] }[] }[];
};

export type DetailInfo = { ref: string; subject: string; item: string; name: string };

export function detailNames(standard: string): DetailInfo[] {
  const p = path.join(ROOT, "pipeline", "manifests", "exams", `${standard}.json`);
  if (!fs.existsSync(p)) return [];
  const m = JSON.parse(fs.readFileSync(p, "utf8")) as Manifest;
  return m.subjects.flatMap((s) =>
    s.items.flatMap((it) => it.details.map((d) => ({ ref: `${s.no}.${it.no}.${d.no}`, subject: s.name, item: it.name, name: d.name })))
  );
}

function walk(dir: string): string[] {
  if (!fs.existsSync(dir)) return [];
  return fs
    .readdirSync(dir, { withFileTypes: true })
    .sort((a, b) => (a.name < b.name ? -1 : 1))
    .flatMap((e) => (e.isDirectory() ? walk(path.join(dir, e.name)) : e.name.endsWith(".md") ? [path.join(dir, e.name)] : []));
}

/** {카드 id: 세부항목 번호들} — examStandards 에 standard 가 있는 공개 카드만. */
export function cardDetails(standard: string): Record<string, string[]> {
  const out: Record<string, string[]> = {};
  for (const f of walk(path.join(ROOT, "content", "questions"))) {
    const text = fs.readFileSync(f, "utf8");
    const m = /^---\n([\s\S]*?)\n---/.exec(text);
    if (!m) continue;
    const fm = parse(m[1]) as { id?: string; examStandards?: string[]; syllabusRefs?: string[] } | null;
    if (!fm?.id || !fm.examStandards?.includes(standard)) continue;
    out[fm.id] = [...new Set((fm.syllabusRefs ?? []).map((r) => r.split(".").slice(0, 3).join(".")))];
  }
  return out;
}
