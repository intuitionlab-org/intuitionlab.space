# Product Surface Information Architecture

This note records the intended top-level information architecture for the formal product surface.

It is not a page-inventory dump.
It explains what each top-level surface is for and why it exists.

## Core Principle

The product is not organized around isolated technical modules.
It is organized around one governance problem:

- internet exposure governance

This means the formal web surface should help users move through:

1. understanding the problem
2. locating the governed object
3. choosing the right operational method
4. reviewing evidence and outcomes

## Top-Level Surface Map

### Home

Purpose:

- explain the top-level product frame
- show current platform state at a glance
- guide the user to the right next surface

Home is not:

- the place where all details live
- a static marketing-only shell detached from runtime state

### Services

Purpose:

- explain the available governance methods
- help the user choose which work surface matches the problem

The services surface answers:

- what kind of exposure problem is this
- which operational method is relevant
- what result can the user expect

Current service-level surfaces:

- application control gateway
- deception defense platform
- operational insights

### Insights

Purpose:

- present analytical records and operator-facing narratives
- convert runtime state into evidence, interpretation, and review material

Insights is not:

- just a secondary blog-like content area
- only a reporting appendage

It is the evidence-reading surface of the platform.

### Console

Purpose:

- provide lightweight operational visibility across work surfaces
- give users a direct way to inspect current state and move into a service-specific view

Console is not:

- the only "real" product surface
- a replacement for the governance object model

It is the lightweight operator workbench.

## Relationship Between Top-Level Surfaces

The intended navigation logic is:

- Home: why this exists
- Services: which method applies
- Insights: what the evidence says
- Console: what is happening now

This gives the product one stable storyline:

- problem frame
- method selection
- evidence review
- operational action

## Current Interpretation

The repository's formal web routes now reflect this structure well enough to be considered the current working baseline.

The next step is not to add more top-level surfaces.
The next step is to make the governed object more explicit inside these surfaces.
