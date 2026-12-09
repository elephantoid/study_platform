import { connection } from "next/server";
import { LiveReviewView, ReviewQueueView, type ReviewItem } from "@/components/review/review-queue-view";
import { getCard, topicName } from "@/lib/content/source";
import { DEMO_REVIEW_QUEUE } from "@/lib/demo/review-queue";
import { formatDueAt } from "@/lib/format";
import { getQueue, getStats, reviewApiUrl } from "@/lib/review/api";
import { ROLE_IDS, type RoleId } from "@/lib/content/types";

export const metadata = { title: "복습 큐 — AI Tech Study Platform" };

/** 한 번에 불러오는 카드 수. 다 풀면 화면의 "큐 다시 불러오기"로 다음 묶음을 받는다. */
const QUEUE_LIMIT = 20;

export default async function ReviewPage({ searchParams }: { searchParams: Promise<{ role?: string | string[] }> }) {
  await connection();
  const base = reviewApiUrl();
  if (!base) return <FileModeReview />;

  // ?role=mle: 그 직무 카드만 큐에 올린다. 모르는 값은 무시하고 전체 큐를 보인다.
  const raw = (await searchParams).role;
  const role = ROLE_IDS.find((r) => r === raw) as RoleId | undefined;
  // API 모드: 서버가 고른 오늘의 큐(docs/API.md §4). 실패는 숨기지 않는다 (콘텐츠 API 와 같은 정책: 500).
  const [queue, stats] = await Promise.all([getQueue(base, QUEUE_LIMIT, role), getStats(base)]);
  const items: ReviewItem[] = (
    await Promise.all(
      queue.items.map(async (i) => {
        const card = await getCard(i.questionId);
        if (!card) return [];
        const dueLabel = i.due ? formatDueAt(i.due, stats.utcOffset) : "새 카드";
        return [{ dueLabel, state: i.state, topicName: await topicName(card.topicId), card }];
      })
    )
  ).flat();
  // 큐가 바뀌면(다시 불러오기) 클라이언트 상태를 새로 시작한다.
  const key = `${role ?? "all"}:${stats.day}:${stats.totalReviews}:${items.map((i) => i.card.id).join(",")}`;
  return <LiveReviewView key={key} items={items} stats={stats} role={role} />;
}

/** 파일 모드: 복습 저장소가 없다. 저장하지 않는 데모 큐 (데모 로그인 빌드에서만 카드가 보인다). */
async function FileModeReview() {
  const demoItems: ReviewItem[] = (
    await Promise.all(
      DEMO_REVIEW_QUEUE.items.map(async (i) => {
        const card = await getCard(i.questionId);
        return card ? [{ dueLabel: i.due, topicName: await topicName(card.topicId), card }] : [];
      })
    )
  ).flat();
  return <ReviewQueueView demoItems={demoItems} />;
}
