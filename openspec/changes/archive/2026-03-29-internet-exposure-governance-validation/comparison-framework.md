## Alternative / Competitor Comparison Framework

Compare current practice and relevant products against the governance loop, not just feature breadth.

## Comparison Dimensions

| Dimension | Question |
| --- | --- |
| Governance object | Does the solution manage one coherent outward exposure object, or only fragments such as routes, certs, or alerts? |
| Responsibility | Can it bind purpose and owner to an internet-facing object? |
| Pre-release control | Can it validate or constrain exposure before it goes live? |
| Runtime visibility | Can it show how the exposed object is actually being contacted? |
| Feedback linkage | Can it tie abnormal contact back to the exact exposed object? |
| Retirement | Can it support “should this still exist?” and retirement workflows? |

## What To Compare Against

### Current Tool Stack

- Gateway / load balancer / ingress products
- Certificate management
- CMDB or service inventory
- Internet attack surface tools
- Detection / logging / SIEM
- Ticketing and approval workflows

### Public Product Families

- Gateway/control-plane products
- External attack surface management products
- Exposure management products
- Deception products

## Likely Outcome Pattern To Test

The current hypothesis is:

- gateway/control-plane tools are strong on control, weak on unified governance object and retirement logic
- exposure-management tools are strong on visibility, weak on change governance and operational responsibility
- deception tools are strong on abnormal-contact visibility, weak on broad exposure lifecycle control

This pattern must be tested, not assumed.

## Decision Rule

If multiple current tools already provide:

- a unified outward exposure object
- owner + purpose binding
- pre-release validation
- runtime feedback linkage
- retirement support

then our product thesis is too weak or too duplicative.

If these capabilities are consistently fragmented across multiple tools and teams, the governance-platform thesis strengthens.
