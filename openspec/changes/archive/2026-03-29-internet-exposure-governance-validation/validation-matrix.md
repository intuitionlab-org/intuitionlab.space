## Validation Matrix

This matrix separates current conclusions into three buckets:

- `Strong external support`: public evidence already points in this direction
- `Plausible but unproven`: internally coherent, but still needs first-hand user proof
- `Refutation risk`: what kind of evidence would force a rewrite

| Conclusion | Current status | External support | Evidence gap | Refutation risk |
| --- | --- | --- | --- | --- |
| The problem domain is broader than gateway configuration and is better framed as exposure governance | Strong external support | Microsoft Defender EASM and Microsoft Security Exposure Management both describe continuous management of external attack surface / exposure, not just gateway policy | Need user language to verify whether teams describe their own work as “exposure governance” or use a different mental model | If target teams consistently describe their problem as a narrower “gateway change management” or “public API onboarding” problem, the top-level framing is too broad |
| A single governance object is needed instead of fragmented config, cert, route, log and event objects | Strong external support | EASM discovery inventories domains, IPs, hosts, pages, certificates and related entities as one external view; public gateway products expose routes/services/upstreams as coordinated objects | Need workflow evidence showing current teams actually suffer from fragmented ownership and cannot answer “why does this entry exist and who owns it?” | If teams already have a clean, unified object and responsibility chain in current tools, our object thesis weakens |
| “Outward exposure entity” is the right governance object abstraction | Plausible but unproven | Public tools imply a multi-layer object, but none use exactly this term | Need interview evidence that teams naturally reason about one unit that combines purpose, entrypoint, exposed capability, owner and risk | If teams never reason in a unified object and only operate on low-level config fragments, the abstraction may be too synthetic |
| Lifecycle governance is the correct core scenario | Plausible but unproven | Public gateway and exposure-management docs emphasize continuous control, monitoring and policy validation; MITRE Engage emphasizes planning, engagement and learning cycles | Need workflow reconstruction of a real internet-facing change from request to retirement | If the real pain is only at one narrow step, such as pre-release validation, a full lifecycle pitch may be too wide for MVP |
| Entry-type entities should be the first MVP primary entity | Plausible but unproven | Gateway products consistently center host, route, listener, service and upstream style objects; these are naturally lifecycle-managed | Need proof that teams anchor responsibility and decision making around public entrypoints first, not around downstream business actions or data assets | If users primarily organize around system/application ownership and not internet entrypoints, entry-type entities may be the wrong first center |
| Access control and deception defense are governance methods, not top-level product names | Plausible but unproven | Kong/Azure/Higress show a stable access-control/control-plane family; MITRE Engage shows deception as a distinct active-defense method | Need user evidence that these methods are understood as ways to manage exposure, not independent buying centers with unrelated owners | If customers buy and run them as completely separate initiatives with no shared object or lifecycle, the method-family view is weak |

## Reference Notes

1. Microsoft Defender EASM discovery describes continuously defining an organization's internet-exposed attack surface and inventorying domains, IP blocks, hosts, pages and certificates.
   Sources:
   - https://learn.microsoft.com/en-us/azure/external-attack-surface-management/what-is-discovery
   - https://learn.microsoft.com/en-us/azure/external-attack-surface-management/

2. Microsoft Security Exposure Management describes unified exposure management across external attack surfaces, cloud and internal assets, reinforcing “governance of exposure” as a legitimate higher-order frame.
   Source:
   - https://learn.microsoft.com/en-us/security-exposure-management/microsoft-security-exposure-management

3. Kong and Azure Application Gateway material both center around externally reachable routing and policy objects such as routes, services, listeners and URL path routing.
   Sources:
   - https://developer.konghq.com/gateway/entities/route/
   - https://docs.konghq.com/gateway/latest/get-started/services-and-routes/
   - https://learn.microsoft.com/en-us/azure/application-gateway/overview
   - https://learn.microsoft.com/en-us/azure/application-gateway/url-route-overview

4. MITRE Engage frames deception as a planning and engagement method rather than a single point tool, supporting our “governance method” interpretation.
   Source:
   - https://engage.mitre.org/wp-content/uploads/2022/04/EngageHandbook-v1.0.pdf
