import Link from "next/link";
import { notFound } from "next/navigation";
import { connection } from "next/server";
import { PresentationPractice } from "@/components/interview/presentation-practice";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { interviewRubric, openRubric } from "@/lib/content/load";
import { getCard } from "@/lib/content/source";
import { getAiStatus } from "@/lib/interview/ai-api";
import { mockApiUrl } from "@/lib/interview/api";
import { isValidCardId } from "@/lib/review/api";

export const metadata = { title: "발표 연습 — AI Tech Study Platform" };

/**
 * 발표 연습 (docs/AI_INTERVIEWER.md §5.5, docs/API.md §8.4). 카드 주제(`?cardId=`, AI 면접관 화면에서 온다) 또는
 * 자유 주제로 3·5·10분 발표를 녹음하거나 글로 낸다. 녹음은 이 Mac 의 whisper-server 가 전사하고 저장하지 않는다.
 */
export default async function PresentPage({
  searchParams,
}: {
  searchParams: Promise<{ cardId?: string | string[] }>;
}) {
  await connection();
  const raw = (await searchParams).cardId;
  const cardId = typeof raw === "string" && raw !== "" ? raw : undefined;
  let promptMd: string | undefined;
  if (cardId !== undefined) {
    if (!isValidCardId(cardId)) notFound();
    const card = await getCard(cardId);
    if (!card) notFound();
    const rubric = openRubric(cardId) ?? interviewRubric(cardId);
    const gradable =
      card.type === "open" &&
      rubric !== null &&
      rubric.criteria.reduce((s, c) => s + Math.max(0, c.points), 0) === 10;
    if (!gradable) {
      return (
        <Shell>
          <Notice
            testId="present-not-gradable"
            title="이 카드로는 발표 연습을 할 수 없습니다"
          >
            10점 채점 기준이 있는 서술형 카드만 주제로 쓸 수 있습니다.{" "}
            <Link
              href="/interview/present"
              className="underline underline-offset-2"
            >
              자유 주제로 연습
            </Link>
          </Notice>
        </Shell>
      );
    }
    promptMd = card.promptMd;
  }
  const base = mockApiUrl();
  const status = base
    ? await getAiStatus(base).catch((e: unknown) => (console.error(e), null))
    : null;

  return (
    <Shell>
      {!base ? (
        <Notice testId="present-file-mode-notice" title="API 서버가 필요합니다">
          발표 전사·평가는 Rust API 가 합니다. <code>STUDY_API_URL</code> 과{" "}
          <code>STUDY_API_TOKEN</code> 을 설정하면 쓸 수 있습니다.
        </Notice>
      ) : !status?.available ? (
        <Notice testId="present-unavailable" title="로컬 모델을 쓸 수 없습니다">
          Ollama 가 꺼져 있거나 모델이 없거나, AI 라우트가 꺼져 있습니다 (
          <code>STUDY_API_TOKEN</code> 필요, docs/SELF_HOSTING.md &quot;로컬
          AI&quot;).
        </Notice>
      ) : (
        <PresentationPractice
          cardId={cardId}
          cardPromptMd={promptMd}
          stt={status.stt === true}
          model={status.model}
        />
      )}
    </Shell>
  );
}

function Shell({ children }: { children: React.ReactNode }) {
  return (
    <div className="mx-auto max-w-3xl space-y-4">
      <header className="space-y-1">
        <p className="text-xs text-slate-500">
          <Link href="/interview" className="underline underline-offset-2">
            모의면접
          </Link>{" "}
          · 발표 연습
        </p>
        <h1 className="text-xl font-bold text-slate-900">발표 연습</h1>
        <p className="text-sm text-slate-600">
          3·5·10분 발표를 녹음하거나 글로 내면 시간·속도·침묵을 재고,
          구조·명확성을 발표 인용과 함께 평가한 뒤 청중 질문(최대 3개)을 냅니다.
        </p>
      </header>
      {children}
    </div>
  );
}

function Notice({
  testId,
  title,
  children,
}: {
  testId: string;
  title: string;
  children: React.ReactNode;
}) {
  return (
    <Card data-testid={testId}>
      <CardHeader>
        <CardTitle className="text-base">{title}</CardTitle>
      </CardHeader>
      <CardContent className="text-sm text-slate-700">{children}</CardContent>
    </Card>
  );
}
