# Real Evidence Rules

This file defines what can and cannot be treated as real evidence.

## 1. Prepared Notes Are Not Evidence

A prepared note file is only a reserved slot.
It becomes evidence only after:

- metadata is filled with a real interview context
- a concrete real example is described
- workflow reconstruction is based on a real conversation
- strong evidence contains real statements or facts

## 2. Mock Seeds Are Never Real Evidence

Files labeled `MOCK-*` or explicitly marked as demonstration artifacts:

- must not be copied into `40-evidence-log.md` as real evidence
- must not directly change `45-decision-scorecard.md`
- must not directly change `50-synthesis.md` as if they were user proof

They exist only to demonstrate the expected shape of a completed research artifact.

## 3. Real Interview Evidence Minimum Bar

Only update formal evidence using an interview note when:

- the interviewee is real
- the case is concrete and recent enough to reconstruct
- the note contains at least one workflow break and one consequence

## 4. Status Meanings

Use these tracker states:

- `prepared`: note exists but no real interview has happened
- `scheduled`: a real interview is booked
- `completed`: a real interview happened and the note is usable
- `blocked`: the slot currently cannot proceed

## 5. Safe Rule

When in doubt:

- keep the note as `prepared`
- do not log the evidence as real
- do not change the scorecard
