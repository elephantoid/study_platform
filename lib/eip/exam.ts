import type { ExamSpec } from "@/lib/content/types";

/** examSpec(manifest)에서 파생한 값. 숫자를 하드코딩하지 않는다 (AG 리뷰 #24, CONTRACT §3.2). */
export const subjectPassCount = (s: ExamSpec) => Math.ceil(s.questionsPerSubject * s.subjectPassRatio - 1e-9);
export const totalPassCount = (s: ExamSpec) => Math.ceil(s.questionsPerSubject * s.subjects * s.averagePassRatio - 1e-9);
