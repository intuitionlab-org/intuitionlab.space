# Endpoint-Observable Facts

This note deliberately stays at the endpoint starting point.

It does not try to generalize upward into a full platform model.
It only asks:

- what facts a public-facing endpoint can observe
- which of those facts are stable enough to become candidate product facts

## Starting-Point Definition

Here, "endpoint" means the concrete public-facing control/observation point where traffic, policy, and interaction records pass through.

Typical examples:

- gateway entry
- public route boundary
- north-south traffic edge
- externally reachable listener / host / path boundary

## Why This Layer Matters

The endpoint is not a random local detail.

It is the place where several high-signal facts naturally converge:

- what is exposed
- where it is exposed
- how it is exposed
- who is touching it
- what happens when they touch it
- what policy or restriction is applied

This makes it a strong starting point for product fact analysis.

## Observable Candidate Fact Families

### 1. Exposure Identity Facts

The endpoint can observe or define:

- public host
- domain
- listener
- route or path rule
- exposed protocol
- target/upstream binding

These facts answer:

- what entry is externally reachable

### 2. Exposure Surface Facts

The endpoint can observe:

- methods or protocol actions allowed
- path patterns
- certificate / TLS presentation
- response profile
- upstream target shape

These facts answer:

- what kind of thing is being exposed

### 3. Access Facts

The endpoint can observe:

- source IP
- source region when derivable
- request frequency
- request timing
- path hit patterns
- method usage patterns
- allowed / denied outcome

These facts answer:

- who is contacting the exposure and how

### 4. Runtime Behavior Facts

The endpoint can observe:

- response status classes
- latency
- retry loops
- error spikes
- suspicious contact bursts
- known-bad or anomalous signatures

These facts answer:

- what is happening around the exposure right now

### 5. Control Facts

The endpoint can observe the currently applied control posture:

- route policy
- access restriction
- auth requirement
- certificate presence
- path rewrite / preserve behavior
- upstream selection

These facts answer:

- what the system is currently doing to shape or restrict the exposure

### 6. Feedback Facts

The endpoint can observe or derive:

- suspicious interactions
- deception-triggered events
- incident queue linkage
- latest evidence summary

These facts answer:

- what operational signal has already accumulated around this exposure

## High-Signal vs Low-Signal Facts

Not every observable endpoint fact deserves first-class product status.

### High-Signal Facts

These are strong candidates for the first product fact model:

- public host / route / entry identity
- upstream target
- access restriction state
- certificate / trust posture
- suspicious interaction evidence
- latest operational feedback around the entry

### Lower-Signal Facts

These are useful, but should not become the product center too early:

- raw packet-level detail
- every individual request header
- every transient low-level metric
- highly tool-specific transport counters

These belong more naturally in drill-down or evidence views.

## Current Working Interpretation

The endpoint can already give us a coherent first fact layer.

It is strong at:

- exposure identity
- exposure surface
- access
- runtime behavior
- control posture
- feedback signal

What it does not fully provide by itself is:

- purpose
- ownership
- business justification
- retirement decision

Those are intentionally excluded from this note because this note is about endpoint-observable facts only.

This note does not say that the families above are final concepts.
It only says they are durable candidates worth further judgement.
