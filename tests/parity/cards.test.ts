/**
 * 패리티 테스트: UI 로더(lib/content/load.ts)와 Rust API(server/, docs/API.md)가 같은 content/ 에서
 * 같은 카드·토픽을 만드는지 비교한다 (재리뷰 N2). 두 구현 중 한쪽만 고치면 여기서 깨진다.
 *
 * STUDY_API_URL (예: http://127.0.0.1:8080) 이 없으면 건너뛴다. CI `web` 워크플로의 parity job 이 서버를 띄워 실행한다.
 * 실행: STUDY_API_URL=http://127.0.0.1:8080 npm run test:parity
 */
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { test } from "node:test";
import { getCard, listCards, listTopics } from "../../lib/content/load";

const API = process.env.STUDY_API_URL?.replace(/\/$/, "");
const skip = API ? false : "STUDY_API_URL 이 없어 건너뜀 (Rust 서버를 띄운 뒤 설정)";

async function get<T>(path: string): Promise<T> {
  const res = await fetch(`${API}${path}`);
  assert.equal(res.status, 200, `${path} → HTTP ${res.status}`);
  return (await res.json()) as T;
}

/** undefined 필드를 지워 JSON 응답과 같은 모양으로 맞춘다. */
const json = (v: unknown) => JSON.parse(JSON.stringify(v));

test("카드 목록이 같다 (GET /api/cards 전량, 항목 필드까지)", { skip }, async () => {
  const items: unknown[] = [];
  for (let offset = 0; ; offset += 200) {
    const page = await get<{ items: unknown[]; total: number }>(`/api/cards?limit=200&offset=${offset}`);
    items.push(...page.items);
    if (items.length >= page.total || page.items.length === 0) break;
  }
  // 둘 다 id 오름차순 (API.md §1 정렬).
  assert.deepEqual(json(listCards()), items);
});

test("카드마다 GET /api/cards/{id} 와 getCard 출력이 필드 단위로 같다", { skip }, async () => {
  const diffs: string[] = [];
  for (const { id } of listCards()) {
    const api = await get<Record<string, unknown>>(`/api/cards/${id}`);
    const ui = json(getCard(id)) as Record<string, unknown>;
    for (const k of new Set([...Object.keys(api), ...Object.keys(ui)])) {
      try {
        assert.deepEqual(ui[k], api[k]);
      } catch {
        diffs.push(`${id}.${k}: ui=${JSON.stringify(ui[k])?.slice(0, 120)} api=${JSON.stringify(api[k])?.slice(0, 120)}`);
      }
    }
  }
  assert.deepEqual(diffs.slice(0, 20), [], `${diffs.length} field diffs`);
});

test("토픽 이름·상위·가중치·cardCounts 가 같다 (GET /api/topics)", { skip }, async () => {
  const api = await get<{ items: Record<string, unknown>[] }>("/api/topics");
  assert.deepEqual(json(listTopics()), api.items);
});

/** frontmatter 에 `hidden:` 이 있는 문항 id. 로더와 따로 파일을 읽어 두 구현을 함께 검사한다. */
function hiddenIdsOnDisk(): string[] {
  const out: string[] = [];
  const walk = (dir: string) => {
    for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
      const p = path.join(dir, e.name);
      if (e.isDirectory()) walk(p);
      else if (p.endsWith(".md")) {
        const front = fs.readFileSync(p, "utf8").split("\n---", 1)[0];
        if (/^hidden:/m.test(front)) out.push(front.match(/^id:\s*(.+)$/m)![1].trim().replace(/^(['"])(.*)\1$/, "$2"));
      }
    }
  };
  walk(path.join(process.cwd(), "content", "questions"));
  return out;
}

test("숨긴 카드(hidden)는 서버와 UI 로더 모두에서 빠진다 (CONTRACT §3)", { skip }, async () => {
  const hidden = hiddenIdsOnDisk();
  // 비어 있으면 아래 반복문이 아무것도 검사하지 않고 통과한다. 지금 정책(정의형 카드 숨김)으로는 1개 이상이다.
  assert.ok(hidden.length > 0, "hidden 카드가 하나도 없다: 검사가 무의미하다");
  const listed = new Set(listCards().map((c) => c.id));
  for (const id of hidden) {
    assert.equal(getCard(id), null, `ui getCard(${id})`);
    assert.ok(!listed.has(id), `ui listCards has ${id}`);
    const res = await fetch(`${API}/api/cards/${id}`);
    assert.equal(res.status, 404, `/api/cards/${id}`);
  }
});
