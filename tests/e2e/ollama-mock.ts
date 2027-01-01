/**
 * e2e 용 가짜 Ollama (docs/AI_INTERVIEWER.md §7). `/api/tags` 와 `/api/chat` 의 응답 모양만 흉내 낸다.
 * 판정은 키워드로 한다: 카드별 표(KEYWORDS)의 키워드가 <answer> 안에 있으면 그 기준을 covered 로 보고,
 * 그 키워드를 답 인용·카드 인용(basis)으로 그대로 쓴다. 그래서 다음 질문이 답에 따라 달라지는지와
 * 인용 표시를 실제 서버 선택 규칙·UI 를 거쳐 확인할 수 있다.
 *
 *   npx tsx tests/e2e/ollama-mock.ts   # 127.0.0.1:${OLLAMA_MOCK_PORT:-11555}
 *
 * 루프백에만 바인딩한다. 실제 모델·외부 호출은 없다.
 */
import { createServer } from "node:http";

/** 카드 id → [기준 id, 키워드]. 키워드는 그 기준의 desc 에 그대로 들어 있다 (basis 인용). */
export const KEYWORDS: Record<string, [string, string][]> = {
  "cme295-2025au-l01-q01": [
    ["c1", "accuracy"],
    ["c2", "recall"],
    ["c3", "조화평균"],
  ],
  // 손코딩 카드 (tests/e2e/fixtures/coding-overlay). 코드 주석의 "투 포인터" 로 c1, 설명의 "시간 O(n)" 으로 c2 (인용은 정규화 뒤 4자 이상이어야 한다).
  "e2e-code-01": [
    ["c1", "투 포인터"],
    ["c2", "시간 O(n)"],
    ["c3", "정렬"],
  ],
};

const PORT = Number(process.env.OLLAMA_MOCK_PORT ?? 11555);
/** 마지막 답에 이 말이 있으면 스키마에 맞지 않는 답을 준다 (서버 502 AI_BAD_OUTPUT → 화면 복구 확인). */
export const FAIL_WORD = "모델오류";
/** 그림 판독 응답 (이미지가 있는 호출). 키워드 accuracy 를 넣어, 판독 글이 점수 근거가 되지 않는지 본다. */
export const DRAWING = "구성 요소: 데이터 → 모델 → 평가\n흐름: 데이터 → 모델 (학습), 모델 → 평가 (accuracy)";
const MODEL = "gemma4:12b";

type Msg = { role: string; content: string };

function cardId(messages: Msg[]): string {
  return /\[카드 ([a-z0-9-]+)\]/.exec(messages[1]?.content ?? "")?.[1] ?? "";
}

function answers(messages: Msg[]): string {
  const last = messages.at(-1)?.content ?? "";
  return [...last.matchAll(/<answer>\n([\s\S]*?)\n<\/answer>/g)].map((m) => m[1]).join("\n");
}

/** 후보자 코드 (서버가 <code> 로 감싸 넣는다). 서버 규칙대로 답처럼 인용할 수 있다. */
function code(messages: Msg[]): string {
  const last = messages.at(-1)?.content ?? "";
  return /<code>\n([\s\S]*?)\n<\/code>/.exec(last)?.[1] ?? "";
}

function mustHave(messages: Msg[]): string[] {
  return [...(messages[1]?.content ?? "").matchAll(/^\[rubric\.mustHave\.\d+\] (.+)$/gm)].map((m) => m[1]);
}

function turn(messages: Msg[]) {
  const kw = KEYWORDS[cardId(messages)] ?? [];
  const a = `${answers(messages)}\n${code(messages)}`;
  return {
    coverage: kw.map(([id, k]) =>
      a.includes(k)
        ? { criterionId: id, status: "covered", answerQuote: k, basis: { field: `rubric.criteria.${id}`, quote: k } }
        : { criterionId: id, status: "missing" }
    ),
    pitfallsHit: [],
    candidates: kw.map(([id, k]) => ({ target: `criterion:${id}`, questionKo: `${k} 부분을 더 설명해 주시겠어요?` })),
  };
}

function grade(messages: Msg[]) {
  // 서버는 채점 호출에 판독 글을 넣지 않는다 (docs/API.md §8.3). 들어오면 형식이 틀린 답을 줘 e2e 가 채점 오류로 깨진다.
  if (messages.some((m) => m.content.includes("<drawing>"))) return { drawingReachedGrader: true };
  const kw = KEYWORDS[cardId(messages)] ?? [];
  const a = `${answers(messages)}\n${code(messages)}`;
  const points: Record<string, number> = {};
  for (const m of (messages[1]?.content ?? "").matchAll(/^\[rubric\.criteria\.([a-z0-9-]+)\] \((\d+)점\)/gm)) points[m[1]] = Number(m[2]);
  const hit = kw.find(([, k]) => a.includes(k));
  const quote = hit?.[1] ?? "없음";
  return {
    criteria: kw.map(([id, k]) => (a.includes(k) ? { id, awarded: points[id] ?? 0, evidence: k } : { id, awarded: 0, evidence: "" })),
    deductionsHit: [],
    mustHaveCovered: mustHave(messages).map((term) => ({ term, covered: a.toLowerCase().includes(term.toLowerCase()) })),
    feedbackKo: "빠진 기준을 한 문장씩 더 보태 보세요.",
    axes: {
      accuracy: hit ? { score: 3, answerQuote: quote, basis: { field: `rubric.criteria.${hit[0]}`, quote } } : { score: null },
      depth: { score: null },
      tradeoff: { score: null },
      delivery: hit ? { score: 3, answerQuote: quote } : { score: null },
    },
    // 띄어쓰기 없는 긴 문자열: 모바일에서 줄바꿈되는지 본다.
    outsideCardNote: `카드 밖 의견: 실제 서비스에서는 PR 곡선도 함께 봅니다. ${"https://example.invalid/" + "x".repeat(300)}`,
  };
}

const server = createServer((req, res) => {
  const send = (status: number, body: unknown) => {
    res.writeHead(status, { "content-type": "application/json" });
    res.end(JSON.stringify(body));
  };
  if (req.method === "GET" && req.url === "/api/tags") {
    return send(200, { models: [{ name: MODEL, model: MODEL, digest: "e2e0mock0digest" }] });
  }
  if (req.method === "POST" && req.url === "/api/chat") {
    let raw = "";
    req.on("data", (c: Buffer) => (raw += c.toString("utf8")));
    req.on("end", () => {
      const body = JSON.parse(raw) as { messages: Msg[]; think?: boolean };
      const lastAnswer = answers(body.messages).split("\n").at(-1) ?? "";
      const hasImage = body.messages.some((m) => (m as Msg & { images?: string[] }).images?.length);
      const content = hasImage
        ? { drawingSummaryKo: DRAWING }
        : lastAnswer.includes(FAIL_WORD)
          ? { nonsense: true }
          : body.think
            ? grade(body.messages)
            : turn(body.messages);
      send(200, { model: MODEL, message: { role: "assistant", content: JSON.stringify(content) }, done: true, done_reason: "stop" });
    });
    return;
  }
  send(404, { error: "not found" });
});

server.listen(PORT, "127.0.0.1", () => console.log(`ollama-mock on 127.0.0.1:${PORT}`));
