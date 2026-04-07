# First-Wave Discovery SOP

Use this when you want the fastest path from “we should do interviews” to “we have usable evidence.”

## Step 1: Align

Read:

- `01-current-position-brief.md`
- `83-analysis-entry-clarification.md`
- `79-concept-judgement-discipline.md`
- `15-first-wave-tracker.md`

Run:

```bash
npm run research:status
npm run research:next
```

## Step 2: Pick The Slot

Choose the next prepared slot from `15-first-wave-tracker.md`.

Open:

- the prepared note file for that slot
- the matching role-specific interview pack

## Step 3: Schedule

Use:

- `12-recruiting-checklist.md`
- `13-outreach-template.md`

If the interview is booked, change the tracker status from `prepared` to `scheduled`.

## Step 4: Run The Interview

During the interview:

- anchor on one recent real example
- use `WORKFLOW-RECONSTRUCTION.md` if the lifecycle gets rich enough
- focus on responsibility, decision, observation and retirement

## Step 5: Clean The Note

Immediately after:

- complete the note
- run:

```bash
npm run research:check:note -- <path-to-note>
```

## Step 6: Log Evidence

Update:

- `40-evidence-log.md`
- `17-contradiction-log.md` if needed

## Step 7: Update Position

After every 2-3 interviews:

- update `45-decision-scorecard.md`
- update `50-synthesis.md`
- use `75-first-wave-review-agenda.md`

## Rule

Do not treat a note as real evidence until it contains:

- a real interview context
- a concrete exposure example
- at least one lifecycle break
- at least one consequence
