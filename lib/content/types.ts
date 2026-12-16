/**
 * UI 가 쓰는 콘텐츠 타입.
 * 정본: docs/CONTRACT.md §4 와 PR #7 docs/API.md (`GET /api/cards/{id}` 는 QuestionView 의 상위 집합).
 * 파일 로더(lib/content/load.ts)와 Rust API 클라이언트(lib/content/api.ts)가 같은 모양을 만들고, lib/content/source.ts 가 STUDY_API_URL 로 둘 중 하나를 고른다.
 */

/** 면접 직무 4개 + 시험 트랙 eip(정보처리기사 필기)·cim(투자자산운용사)·cca(신용분석사)·skct(SKCT 인지역량). 주인 결정 2026-12-02, skct 2026-12-17. */
export type RoleId = "mle" | "rs" | "agent" | "ds" | "eip" | "cim" | "cca" | "skct";
export const ROLE_IDS: RoleId[] = ["agent", "mle", "rs", "ds", "eip", "cim", "cca", "skct"];
/** 모의고사 구조(manifest examSpec)가 있는 시험 트랙. cim·cca·skct 는 trackSpec 만 있어(과목별 문항 수가 다르거나 합격 기준이 없어 모의고사 미지원) 일반 대시보드를 쓴다 (CONTRACT §3.2·§3.4). */
export const EXAM_TRACKS: RoleId[] = ["eip"];

/** pipeline/manifests/exams/<standard>.json 의 examSpec (schema `$defs/examSpec`). */
export type ExamSpec = {
  track: RoleId;
  rootTopic: string;
  name: string;
  subjects: number;
  questionsPerSubject: number;
  minutes: number;
  subjectPassRatio: number;
  averagePassRatio: number;
  choiceCount: number;
};

/** 화면 표시 이름. 서버 로더(load.ts)와 대시보드 컴포넌트가 함께 쓴다. */
export const ROLE_NAMES: Record<RoleId, string> = {
  agent: "Agent Engineer",
  mle: "ML Engineer",
  rs: "Research Scientist",
  ds: "Data Scientist",
  eip: "정보처리기사 필기",
  cim: "투자자산운용사",
  cca: "신용분석사",
  skct: "SKCT 인지역량",
};

export type ContentStatus = "draft" | "reviewed" | "published";
export type Reuse = "verbatim" | "summary_link" | "link_only";

export type Attribution = {
  sourceId: string;
  license: string;
  reuse: Reuse;
  attribution: string;
  url: string;
};

/** 개념 카드(concept)와 퀴즈 카드(open·mcq)의 구분. API.md `type=quiz` 와 같다. */
export type CardType = "concept" | "open" | "mcq";
export type QuizType = Exclude<CardType, "concept">;
export const isQuizType = (t: CardType): t is QuizType => t !== "concept";

export type Difficulty = "basic" | "intermediate" | "advanced";

export type FollowUpItem = {
  id: string; // <cardId>-f<order>
  order: 1 | 2 | 3;
  promptMd: string;
  hintKo: string;
  rubricKeywords: string[]; // 의미 일치로 채점. 문자열 포함 검사 아님 → UI 는 채점하지 않는다
  modelAnswerKo: string;
  sampleFeedbackKo?: string;
  maxScore: number;
};

export type SegmentRef = { id: string; lectureId: string; videoId: string; startSec: number };

/** GET /api/cards/{id} (API.md §2) */
export type CardView = {
  id: string;
  topicId: string;
  sourceId: string;
  type: CardType;
  difficulty: Difficulty;
  roles: RoleId[];
  status: ContentStatus;
  promptMd: string;
  explanationMd?: string; // concept (mcq 해설은 답 제출 뒤 채점 응답으로만 온다)
  choices?: string[]; // mcq. answerIndex 는 서버에만 있다
  modelAnswerKo?: string; // open. UI 는 풀이 전에는 숨긴다
  reviewTarget: { noteId?: string; segment?: SegmentRef; cardId?: string }; // cardId: 오답 시 볼 개념 카드 (eip)
  attribution: Attribution;
  followUps?: [FollowUpItem, FollowUpItem, FollowUpItem];
};

/** GET /api/cards 목록 항목 */
export type CardSummary = Pick<
  CardView,
  "id" | "type" | "topicId" | "sourceId" | "difficulty" | "roles" | "status" | "promptMd"
> & { hasFollowUps: boolean };

/** GET /api/topics 항목 */
export type Topic = {
  id: string;
  name: string;
  parentId?: string;
  roles: Partial<Record<RoleId, number>>; // 1–3 정수 (3 = 핵심)
  cardCounts: { concept: number; quiz: number };
};

/**
 * GET /api/roles/:roleId/dashboard.
 * CONTRACT §4 Dashboard 와 같다 (출처 배지는 lectures[].attribution, topics[].sources 로 그린다).
 */
export type Dashboard = {
  role: { id: RoleId; name: string };
  dueCount: number; // 사용자 상태가 없으면 0. API 모드면 페이지가 그 직무 큐의 지금 복습 + 남은 새 카드 수로 채운다
  topics: {
    id: string;
    name: string;
    weight: number; // topics.yaml roles 값 1–3
    cardCounts: { concept: number; quiz: number };
    sources: Attribution[];
  }[];
  lectures: {
    id: string;
    course: string;
    term: string;
    title: string;
    durationSec: number;
    status: ContentStatus;
    attribution: Attribution;
  }[];
};

export type SlideStudyUnit = {
  slideId: string;
  slideNumberLabel: string;
  slideTitle: string;
  timestampSec: number;
  slideVisualBullets: string[];
  explanationArticleMd: string;
  keyTakeawayKo: string;
  notebookLmPrompt: string;
  generatedBy: "antigravity" | "notebooklm" | "human";
};

export type ReadingSentence = { textKo: string; fromSec: number; toSec: number };
export type ReadingParagraph = { sentences: ReadingSentence[] };

export type LectureSyllabus = {
  lectureNo: number;
  date: string;
  instructor: string;
  syllabusUrl: string;
  slidesTitle?: string;
  slidesUrl?: string;
  deckPageCount?: number;
  notebookLmUrl?: string;
  readingLinks: { title: string; url: string }[];
};

export type LectureSegmentView = {
  id: string;
  startSec: number;
  endSec: number;
  title: string; // YouTube 챕터 제목
  summaryKo?: string; // 생성 콘텐츠: draft 면 서버가 뺀다
  slideRange?: string; // 생성 콘텐츠
  slideUnits?: SlideStudyUnit[]; // 생성 콘텐츠
  /** 생성 콘텐츠(파이프라인): 교재식 읽기 본문. 문장마다 근거 자막 구간(초) */
  readingParagraphs?: ReadingParagraph[];
  questions: { id: string; type: CardType }[]; // content/questions 의 reviewTarget.segmentId 에서 역으로 만든다
};

/** GET /api/lectures/:id. draft 면 생성 콘텐츠(summaryKo, syllabus, slideUnits, readingParagraphs)가 빠진 채로 온다. */
export type LectureView = {
  id: string;
  sourceId: string;
  course: string;
  term: string;
  title: string;
  videoId: string;
  durationSec: number;
  status: ContentStatus;
  generatedContentShown: boolean;
  syllabus?: LectureSyllabus;
  segments: LectureSegmentView[];
  attribution: Attribution;
};

export type LectureSummary = Pick<
  LectureView,
  "id" | "course" | "term" | "title" | "durationSec" | "status" | "attribution"
>;

/** 데모 큐(lib/demo/review-queue.ts) 모양. 실제 API 응답은 ReviewQueueResponse. */
export type ReviewQueue = { items: { questionId: string; due: string; topicId: string }[] }; // due: ISO date

export type FsrsRating = 1 | 2 | 3 | 4;

/** FSRS 카드 상태 (docs/API.md §4). */
export type ReviewState = "new" | "learning" | "review" | "relearning";

/** GET /api/review/queue (docs/API.md §4). due 는 RFC 3339, 새 카드는 null. */
export type ReviewQueueResponse = {
  items: {
    questionId: string;
    type: "concept" | "open" | "mcq";
    topicId: string;
    status: ContentStatus;
    state: ReviewState;
    due: string | null;
  }[];
  dueCount: number;
  newCount: number;
  laterToday: number;
  newLimit: number;
  day: string; // YYYY-MM-DD (서버 STUDY_UTC_OFFSET 기준)
};

/** POST /api/review/{id} */
export type ReviewResult = {
  questionId: string;
  rating: FsrsRating;
  state: ReviewState;
  nextDue: string;
  scheduledDays: number;
  stability: number;
  difficulty: number;
  reps: number;
  lapses: number;
  lastReview: string;
};

/** GET /api/review/stats */
export type ReviewStats = {
  day: string;
  utcOffset: string; // "+09:00"
  reviewedToday: number;
  againToday: number;
  newToday: number;
  dueNow: number;
  laterToday: number;
  newAvailable: number;
  newLimit: number;
  byType: { concept: { reviewedToday: number; dueNow: number }; quiz: { reviewedToday: number; dueNow: number } };
  tracked: number;
  totalReviews: number;
};
