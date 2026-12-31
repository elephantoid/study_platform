"use server";

import { getCard } from "@/lib/content/source";
import type { CardView } from "@/lib/content/types";
import { isValidCardId } from "@/lib/review/api";

/**
 * 약점 연습에서 다음 문항을 가져온다. CardView 에는 답 키·해설이 없다(CONTRACT §3.2). 채점은 기존 submitMcq 가 한다.
 * 시험 트랙(eip) 4지선다만 돌려준다.
 */
export async function loadWeakCard(id: unknown): Promise<CardView | null> {
  if (typeof id !== "string" || !isValidCardId(id)) return null;
  const card = await getCard(id);
  return card && card.type === "mcq" && card.roles.includes("eip") ? card : null;
}
