# Endpoint-Controllable Facts

This note records what the endpoint starting point can directly control, not just what it can observe.

The purpose is to avoid mixing:

- facts we can only watch
- facts we can directly shape

## Core Principle

An endpoint-grounded product can only promise strong action where the endpoint truly has control authority.

This matters because product scope should be grounded in actual leverage, not just visibility.

## Controllable Candidate Fact Families

### 1. Exposure Definition Control

The endpoint can directly control:

- whether an entry exists
- which host / route / path is active
- which upstream target is bound
- how path rewriting or preservation works
- which protocol-facing shape is exposed

This is the strongest direct control layer.

### 2. Access Restriction Control

The endpoint can directly control:

- allow / deny behavior
- authentication gates
- condition-based access limits
- source-based restrictions
- route-level restriction posture

This is the second strongest direct control layer.

### 3. Trust / Certificate Control

The endpoint can directly control:

- certificate binding
- trust presentation
- whether an entry is allowed to be in a "ready" posture without required certificate material

This matters because trust posture is not just metadata.
It directly shapes how exposure is made real.

### 4. Deception / Response Shaping Control

Where deception capability is attached, the endpoint can directly control:

- which response profile is presented
- which deceptive surface or decoy behavior is used
- how suspicious contact is routed into visibility

This is not the same as observing an attacker.
It is actively shaping the interaction surface.

### 5. Feedback Routing Control

The endpoint can often directly control:

- which interactions become tracked events
- which event flows trigger queueing
- which signal paths feed evidence views

This is weaker than route/access control, but still a real control surface.

## What The Endpoint Usually Cannot Fully Control

The endpoint usually cannot fully control:

- why the exposure exists
- who should be the ultimate owner
- whether the exposure is business-justified
- whether the organization should retire it

Those are decisions around the endpoint.
They are not endpoint-native control facts.

## Product Implication

If we stay strictly at the endpoint layer, the strongest product promise is:

- define the exposed entry
- restrict the exposed entry
- shape the exposed entry
- surface feedback around the exposed entry

This is already a strong and coherent product slice.

It means the endpoint-grounded product can be concrete without pretending it already owns the whole governance stack.

This note still does not finalize concept names.
It only records the strongest direct-control candidates.
