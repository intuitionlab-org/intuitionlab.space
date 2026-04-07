# MVP Primary Entity Model

This note records the current working model for the MVP primary object.

## Core Statement

The MVP primary object is:

- an entry-type outward exposure entity

This is the smallest governed object that should be able to complete the minimum loop:

- registration
- validation
- observation
- convergence
- retirement

## Why This Object

Current implementation already has strong support for entry-oriented control and signal:

- ACG carries host, upstream, path, route and certificate-related control
- DDP carries runtime events and incident-like feedback

What is missing is not raw capability.
What is missing is the governance center that binds these capabilities to one object.

## Minimum Identity

An entry-type outward exposure entity must be able to answer:

- why this thing is exposed
- where it is exposed
- what capability or content it exposes
- who owns it
- what its current state is
- what evidence now exists around it
- whether it should continue, converge, or retire

## Minimum Fields

The exact implementation schema is still open, but the MVP object should have at least these field groups:

### 1. Identity

- entity id
- display name
- entity type
- current status

### 2. Intent

- exposure reason
- expected audience or access context
- business or operational purpose

### 3. Entry Definition

- public host or entrypoint
- route or path shape when relevant
- upstream or target binding
- exposure protocol / interface shape

### 4. Ownership

- responsible owner
- responsible team
- review or escalation contact

### 5. Control Posture

- access restriction posture
- certificate / trust posture when applicable
- route / policy posture

### 6. Runtime Feedback

- observed events
- incidents
- suspicious interaction patterns
- latest evidence summary

### 7. Governance Decision State

- validated / not validated
- under review / accepted / needs convergence
- retirement candidate / retired

## What ACG, DDP, and Insights Become

Under this model:

- ACG is not the primary object
- DDP is not the primary object
- Insights is not the primary object

Instead:

- ACG provides control and exposure-definition capability for the primary object
- DDP provides runtime feedback and adversarial signal around the primary object
- Insights provides evidence synthesis and operator-readable interpretation for the primary object

## MVP Boundary

The MVP should not attempt to model every outward-facing thing at once.

It should prove one complete governance loop around entry-type entities first.

That means:

- domains
- hosts
- routes
- entrypoint-bound capability exposure

are the correct center of gravity for the first working object model.
