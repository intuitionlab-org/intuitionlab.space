## Interview Guide

The goal is not to ask for feature requests.
The goal is to reconstruct how teams currently create, justify, monitor and retire internet-facing exposure.

## Priority Personas

Interview in this order:

1. Platform engineering / infrastructure team
2. Security operations or security governance team
3. Service owner responsible for a public entrypoint

Use at least two different organizations or business lines if possible.

## Interview Sections

### 1. Warm-up

- What kinds of internet-facing services or entrypoints are you personally responsible for?
- When a new public-facing endpoint needs to go live, what role do you play?

### 2. Workflow Reconstruction

- Walk me through the most recent time a new internet-facing entrypoint was created.
- Where was the request initiated?
- Who approved it?
- Who configured the gateway, certificate, path or route?
- Who decided it was safe enough to expose?
- After it was live, how did you know what was happening to it?
- If that entrypoint needed to be retired today, who would make that decision and who would execute it?

### 3. Governance Pain

- Which part of that flow is most fragile?
- Where do things become unclear: ownership, justification, policy, observation, or retirement?
- What kind of exposure mistake are you most afraid of?
- Are there internet-facing entries that nobody wants to touch because no one is sure why they still exist?

### 4. Current Tooling

- Which tools do you use today for gateway configuration, certificates, internet asset visibility, detection and incident handling?
- Where do these tools stop helping?
- Which of these tools knows why an exposure exists and who owns it?
- Which of these tools helps you decide whether an exposure should still exist?

### 5. Decision and Budget Signals

- If you could remove one category of uncertainty from internet-facing change, what would it be?
- Which team would care enough to sponsor a solution to that problem?
- Would the problem be funded out of platform, security, or compliance budgets?

## Evidence Capture Template

For each interview, capture:

- Role
- Org type
- Public entrypoint example discussed
- Current workflow summary
- Biggest governance break
- Current fallback / workaround
- Buying center guess
- Strong quote or concrete incident

## What Counts As Strong Evidence

A statement is strong evidence when it contains:

- a concrete recent example
- a named team or owner
- a broken workflow step
- a real consequence (delay, outage risk, uncertainty, audit pain, or security exposure)

Avoid upgrading opinions like “this would be nice” into product truth.
