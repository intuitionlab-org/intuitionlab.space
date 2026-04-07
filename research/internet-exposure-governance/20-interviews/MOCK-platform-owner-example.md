# Mock Interview Note

## Metadata

- Date: 2026-03-31
- Interviewer: internal seed
- Interviewee: mock platform owner
- Role: platform / infrastructure owner
- Org / team type: internal simulated example
- Interview slug: mock-platform-owner-example

## Real Example Discussed

- This is a **mock seed** used to demonstrate how a completed interview note should look.
- The discussed case is a production public API entrypoint that required domain, certificate and upstream changes.

## Workflow Reconstruction

- Trigger: a partner integration needed a new public callback entrypoint
- Who initiated it: the application team
- Who approved it: platform lead after informal security review
- Who configured it: platform team across gateway and certificate systems
- Who owned it after go-live: ownership was unclear between application lead and platform operations
- How it was observed: application logs and gateway metrics were checked separately
- How retirement would happen: nobody was confident they could retire it quickly without extra investigation

## Pain Points

- Ownership gap: no single system captured final owner and reason for exposure
- Decision gap: go-live decision depended on experienced operators rather than explicit policy
- Observation gap: runtime signal was split between gateway, application logs and alerts
- Retirement gap: team feared removing the entrypoint because downstream dependencies were unclear

## Existing Tool Stack

- Gateway / ingress: separate gateway control plane
- Certificate tooling: separate certificate management
- Asset visibility tooling: partial asset inventory
- Detection / logging: split across application logs and security monitoring
- Ticketing / workflow: generic workflow system with no exposure-specific object

## Strong Evidence

- “We know the route and certificate, but not one place that says why this still exists.”
- “If you asked me to retire it today, I would need to find three different people first.”
- “We can see traffic, but not in one place that ties it back to ownership.”

## Weak Signals / Open Questions

- The team did not clearly distinguish between route-level and service-level ownership
- It remains unclear whether security or platform would sponsor a fix first

## Preliminary Interpretation

- Supports the top-level frame being broader than gateway configuration alone
- Supports lifecycle governance as a more realistic core scenario than isolated configuration management
- Supports the hypothesis that entry-like objects are a strong first anchor
