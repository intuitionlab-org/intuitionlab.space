# First-Wave Sampling Plan

## Objective

Collect enough first-hand workflow evidence to decide whether the current top-level frame should stand or be rewritten.

## Minimum Sample

Target:

- 2 platform / infrastructure owners
- 2 security governance or security operations roles
- 1 public service owner or application owner

This gives 5 concrete workflow examples, which matches the current continue threshold.

## Priority Order

1. Platform / infrastructure owners
   Reason:
   They usually hold the clearest view of entrypoint creation, routing, certificates and release risk.

2. Security governance / secops
   Reason:
   They see where visibility, ownership and retirement break down after exposure.

3. Service owners
   Reason:
   They can confirm whether the governance object is meaningful outside infrastructure teams.

## What Must Vary

Across the first 5 interviews, vary at least:

- one production internet API case
- one admin / management surface case
- one temporary or campaign-driven public exposure case
- one retirement / legacy cleanup case if possible

## Completion Rule

Do not declare the first wave “complete” until:

- all 3 persona groups are represented
- at least one full change lifecycle has been reconstructed end to end
- at least one “should have been retired but wasn’t” case has been discussed
