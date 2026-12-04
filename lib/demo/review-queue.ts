import type { ReviewQueue } from "@/lib/content/types";

/**
 * 파일 모드(STUDY_API_URL 없음) 전용 데모 복습 큐. 저장소가 없어서 서버 응답 대신 쓴다. API 모드는 GET /api/review/queue (API.md §4).
 * id 는 실제 content/questions 의 카드다. due 는 CONTRACT §4 대로 ISO date.
 */
export const DEMO_REVIEW_QUEUE: ReviewQueue = {
  items: [
    { questionId: "cs329z-2026au-l01-q01", due: "2026-11-26", topicId: "ai-agents" },
    { questionId: "boost-algo-004", due: "2026-11-26", topicId: "algorithm" },
    { questionId: "cme295-2025au-l01-q01", due: "2026-11-26", topicId: "machine-learning" },
    { questionId: "eip-db-q017", due: "2026-11-26", topicId: "eip-w-db-sql-use" }, // 정보처리기사 4지선다
  ],
};
