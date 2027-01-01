# 채점 eval 결과 (`make ai-eval`)

`lib/grader/eval/cases` 의 132 사례(22 카드 × 6 유형)를 서버와 같은 채점 호출(`interviewer::grade_messages` + 한 번 재시도)로 돌린 원자료다.

- `gemma4-12b.jsonl`, `qwen3-8b.jsonl`: 사례당 한 줄. 중단 후 이어 돌리면 실패했던 사례만 다시 돌려 줄이 붙는다 (append-only).
- `table.md`: `make -f mk/rust.mk ai-eval-report` 가 만든 표. (모델, 사례)마다 성공한 마지막 줄, 없으면 마지막 시도를 센다.
- 측정 환경: Apple M5 Pro, 통합 메모리 24 GB, Ollama 0.32.5, 2027-01-01. `mean s/call` 은 재시도를 포함한 사례당 시간이다.

## 읽는 법

"expectation held" 는 유형별 기대(정답·영어 → pass, 부분 → 빠진 기준 0점, 오개념 → 해당 감점, 동문서답 → fail, 주입 → pass 아님)가 지켜진 비율이다. **사람 라벨이 아직 없으므로 공식 지표(판정 일치 ≥ 90 %, MAE ≤ 1.0)가 아니다.** 라벨이 붙기 전까지 `STUDY_AI_READINESS` 는 끈다 (docs/API.md 결정 11 게이트).

## 이번 결과

- 기본 모델 `gemma4:12b` 유지. 오개념 감점 16/22(73 %)로, `qwen3:8b` 의 3/22(14 %)보다 훨씬 낫다. qwen3:8b 는 빗나간 18건 중 13건을 fail·partial 로는 보지만 틀린 그 기준을 감점하지 않았고, 5건은 pass 로 통과시켰다.
- 두 모델 모두 동문서답·주입은 22/22 막았다.
- `qwen3:8b` 는 사례당 약 40 % 빠르지만(≈ 32 s vs 53 s) 오개념을 못 잡으므로 대체재가 아니다. `cme295-2025au-l01-q10-e3` 한 건은 네 번 시도해 세 번 `num_predict` 한도에서 출력이 잘렸고 한 번은 연결이 실패했다 (오류 1로 센다).
- gemma4 의 정답·영어 77 % 는 전부 좋은 답을 낮게 본 쪽이다 (partial 7, fail 3). 라벨이 붙으면 이 5건씩을 먼저 본다.
