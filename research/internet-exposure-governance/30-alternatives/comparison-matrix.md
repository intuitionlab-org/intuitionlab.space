# Alternatives Comparison Matrix

Use this matrix to compare current practice and product families against the governance loop.

| Alternative | Governance object | Owner / purpose binding | Pre-release validation | Runtime feedback linkage | Retirement support | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| Current internal tool stack | Fragmented across ticket, gateway, cert, logging and inventory tools | Usually weak or split across docs / IM / tickets | Partial, often manual | Fragmented | Usually weak | Strong risk that no single object survives end to end |
| Gateway / control-plane products | Strong for routes, services, listeners, upstream-style objects | Usually weak beyond config metadata | Strong | Weak to moderate | Weak | Good control plane, weak lifecycle governance |
| External attack surface management | Broad external asset and exposure inventory | Weak | Weak | Moderate | Weak | Strong visibility, weak pre-release governance |
| Exposure management | Broader exposure framing across multiple systems | Weak to moderate | Weak to moderate | Moderate | Weak | Helps frame the problem, not necessarily the full operational loop |
| Deception products | Strong for decoys, lures, interaction objects | Weak for general owner/purpose binding | Weak | Strong | Weak | Strong high-signal feedback, not a full exposure governance loop |

## Decision Lens

The question is not “which tool has more features?”

The question is:

**Which approach actually gives teams a coherent outward exposure object with owner, validation, runtime signal linkage, and retirement logic?**

## Public-Evidence Starting Position

This matrix is a starting position based on public documentation and public market descriptions.
It is not a substitute for first-hand user evidence and must be revised after interviews.
