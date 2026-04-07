# Hypothesis To Question Map

Use this map before and after interviews.
It keeps the team focused on what each question is supposed to validate.

## Hypothesis 1: The top-level frame is broader than gateway configuration

Questions:

- When your team talks about this problem internally, what words do you use?
- Is the hardest part gateway configuration itself, or the broader process around internet-facing exposure?
- If your gateway config were perfect, what uncertainty would still remain?

Signals that support:

- users describe the problem as visibility, responsibility, exposure, release risk, or retirement

Signals that weaken:

- users only talk about missing gateway features

## Hypothesis 2: A coherent outward exposure object is needed

Questions:

- What is the smallest “thing” you think you are managing when something is publicly exposed?
- Do route, domain, certificate, owner and runtime signal all come together anywhere today?
- When something abnormal happens, can you point to one named object everyone agrees on?

Signals that support:

- users reconstruct one coherent unit, even if the tools are fragmented

Signals that weaken:

- users only think in isolated fragments with no stable shared object

## Hypothesis 3: Lifecycle governance is the right core scenario

Questions:

- Walk me through a recent internet-facing change from request to current state
- Where did it almost fail?
- How would this exposure eventually be retired?

Signals that support:

- pain spans more than one step of the lifecycle

Signals that weaken:

- pain is isolated to a single narrow configuration gap

## Hypothesis 4: Entry-type entities should be the first MVP primary entity

Questions:

- What was the first concrete thing you had to define when this exposure went live?
- Did your team think first in terms of host / route / listener / public entrypoint, or something else?
- If you had to review your public exposure inventory tomorrow, what would be the first list you would ask for?

Signals that support:

- users anchor on publicly reachable entrypoints first

Signals that weaken:

- users consistently anchor on systems, teams or datasets instead

## Hypothesis 5: Access control and deception are governance methods, not top-level product names

Questions:

- Do you see controlling access and detecting hostile contact as parts of one problem or as unrelated domains?
- When you think about public exposure risk, do control and detection belong in the same decision process?

Signals that support:

- users describe both as ways of managing public exposure risk

Signals that weaken:

- users treat them as entirely separate budgets, owners and workflows
