# Syntax 02 · Text calls

This draft freezes a comparison of the existing namespace spelling and an experimental receiver spelling on the same pinned Blasto compiler. The [protocol](protocol.json) records the model, selection rules, scoring and request hashes. The [case manifest](cases.json) contains the 32 reading, 32 writing and 32 repair exercises with their saved inputs and expected behavior.

The experimental translator lives in this folder. Model calls use the pinned untuned Qwen model on the local machine. The decision is pending paired measurements and independent review.

## First measurement

The first reading answers scored 14/32 with namespace calls and 15/32 with receiver calls. The receiver gained four cases and lost three. Both spellings got 11 cases right and 14 wrong. Three replies stopped at the token limit and counted as failures. The [scored records](records.jsonl) and [paired counts](results.json) include every reading reply. Writing and repair are in progress.
