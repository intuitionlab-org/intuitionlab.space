## Evidence Thresholds

This document defines what evidence is strong enough to keep pushing the current product direction, and what evidence should force us to rewrite it.

## Continue Threshold

We should continue with the current top-level framing only if we can collect all of the following:

1. At least 5 concrete workflow examples from target users involving real internet-facing changes
2. Repeated evidence that ownership and purpose are fragmented or hard to answer
3. Repeated evidence that current tool stacks split control, visibility and retirement across different systems
4. At least 2 strong indications that platform/security teams would sponsor solving this as a governance problem, not just a feature gap

## Rewrite Threshold

We should rewrite the current direction if any of the following is consistently observed:

1. Users do not think in terms of a coherent outward exposure object
2. The most painful problem is not lifecycle governance but a much narrower issue, such as a single missing feature in existing gateway tooling
3. Existing tool stacks already provide a coherent object with owner, validation, runtime feedback and retirement support
4. The buying center is too fragmented for a single governance-platform story to hold

## Key Decisions To Revisit If Rewrite Threshold Is Hit

- Replace “internet exposure governance” with a narrower problem frame
- Change the primary governance object
- Change the MVP primary entity from entry-type exposure entities to something else
- Reorder or reduce the governance methods we currently assume
