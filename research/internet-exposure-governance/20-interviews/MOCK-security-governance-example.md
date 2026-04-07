# Mock Interview Note

## Metadata

- Date: 2026-03-31
- Interviewer: internal seed
- Interviewee: mock security governance role
- Role: security governance / secops
- Org / team type: internal simulated example
- Interview slug: mock-security-governance-example

## Real Example Discussed

- This is a **mock seed** used to demonstrate how a completed interview note should look.
- The discussed case is an exposed admin surface that began receiving abnormal access attempts.

## Workflow Reconstruction

- Trigger: security team observed repeated abnormal login attempts against an internet-facing admin endpoint
- Who initiated it: the endpoint already existed; the trigger came from security observation
- Who approved it: historic approval path was unclear
- Who configured it: originally platform team, later touched by application operations
- Who owned it after go-live: ownership was disputed
- How it was observed: security saw alerts but could not immediately map them to a coherent exposure object
- How retirement would happen: would require manual coordination across platform and app teams

## Pain Points

- Ownership gap: no one could immediately answer who owned the exposure
- Decision gap: security could identify abnormal contact but not the governing reason for the exposure
- Observation gap: alert-to-object linkage was weak
- Retirement gap: there was no confident path from “this seems wrong” to “this is retired”

## Existing Tool Stack

- Gateway / ingress: existing public entry config
- Certificate tooling: separate
- Asset visibility tooling: broad but not ownership-rich
- Detection / logging: better than platform side, but detached from purpose and owner
- Ticketing / workflow: ad hoc escalation

## Strong Evidence

- “We can see the signal, but we can’t immediately say why this exposure still exists.”
- “Detection is not the hard part; linking the alert to action is.”
- “Security knows it looks wrong, but doesn’t own the retirement path.”

## Weak Signals / Open Questions

- It is not clear whether the team would prefer a governance platform or better glue across existing tools

## Preliminary Interpretation

- Supports the need for a coherent outward exposure object
- Supports the importance of runtime feedback linkage and retirement logic
- Supports treating risk feedback as part of the governance loop, not a detached analytics layer
