# Endpoint Candidate Relation Kernel

This note does not define the final product model.

It records the minimum candidate relations that repeatedly appear when we start from the endpoint and ask what is actually happening there.

The goal is to prevent a second mistake:

- keeping only candidate items
- but never making the relations between them explicit

## Core Rule

At this stage, we should not ask only:

- what items exist near the endpoint

We must also ask:

- what relations are irreducible at that starting point

If a relation is necessary to describe what the endpoint is actually doing, that relation deserves explicit treatment even before final naming.

## Candidate Relation Kernel

### 1. Something externally reachable points to something behind it

This is the most basic relation.

Without it, there is no meaningful "exposure" to discuss at all.

Current candidate reading:

- host / route / listener / path entry
- points to upstream / target / service-side capability

This relation is strong because:

- both sides can persist over time
- the link can be configured
- the link can be changed while the two sides remain identifiable

### 2. Some outside contact reaches the externally reachable thing

This is the basic contact relation.

Current candidate reading:

- caller / source / session / request attempt
- reaches host / route / entry

This relation is strong because:

- it is native to the endpoint starting point
- it is the minimum runtime interaction that makes the system interesting

### 3. Some applied constraint governs either the reachable thing or the contact

This is the basic control relation.

Current candidate reading:

- policy / auth gate / certificate requirement / path mode / response shaping
- governs entry definition or governs contact behavior

This relation matters because:

- the endpoint is not only observing
- it is also actively shaping what is allowed, denied, trusted, or presented

### 4. Some contact produces some signal

This is the basic feedback relation.

Current candidate reading:

- request / suspicious contact / interaction
- produces event / anomaly / incident-worthy signal

This relation matters because:

- feedback is not floating in the system
- it is attached to real interaction

### 5. Some signals and states are organized into explanation

This is the basic interpretation relation.

Current candidate reading:

- signals, counts, current state
- are organized into summary / insight / evidence narrative

This relation is weaker than the earlier ones because:

- it is derived, not native
- it depends on previous facts already existing

But it is still necessary because the product is not only a raw control plane.

## Direct vs Derived Relations

The strongest current distinction is:

### Direct relations

- reachable thing points to target
- contact reaches reachable thing
- constraint governs reachable thing or contact
- contact produces signal

These are close to endpoint-native reality.

### Derived relations

- signals and current state are organized into explanation

This is not raw endpoint fact.
It is interpretation built from earlier facts.

## Current Safe Conclusion

At the current stage, the safest position is:

- do not stabilize final object names too early
- but do stabilize the candidate relation kernel

Because without the relation kernel, item lists become misleading:

- they look structured
- but they do not yet explain what the system is actually doing

## Immediate Modeling Consequence

If later implementation work proceeds from this note, it should first preserve these relations explicitly before trying to design a higher-order governance object.
