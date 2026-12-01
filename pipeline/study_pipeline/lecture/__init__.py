"""Lecture grounding pipeline: transcript evidence pack -> claims ledger -> deterministic checks.

Design: docs/LECTURE_PIPELINE.md. No model calls live in this package yet (PR 1).
Everything under RAW_DIR/work/ holds transcript text and must never be committed (CONTRACT §3.1).
"""
