## Method Spectrum

This note captures the current top-level interpretation of governance methods without forcing final module ownership too early.

## 1. Governance Goal

The goal is not “operate one tool.”
The goal is to continuously determine whether an outward exposure entity should exist, how it should be exposed, how it should be observed, and when it should be constrained or retired.

## 2. Method Families

### Exposure Operations

Focus:

- why the entity exists
- who owns it
- when it should change
- when it should be retired

### Access Control

Focus:

- who can reach the entity
- how they can establish contact
- what degree of access is allowed

### Deception Defense

Focus:

- making abnormal contact visible
- creating high-signal interaction paths
- turning hostile or suspicious contact into usable feedback

### Risk Feedback

Focus:

- converting contact into governance input
- deciding whether the entity remains reasonable
- triggering restriction or retirement actions

## 3. Relationship To The Governance Object

The object remains primary.

Method families are not the object; they are ways of acting on the object.

```text
Outward Exposure Entity
  ├─ exposure operations
  ├─ access control
  ├─ deception defense
  └─ risk feedback
```

## 4. MVP Implication

The first MVP should not try to fully realize every method family at equal depth.

The current working order is:

1. exposure operations
2. access control
3. basic risk feedback
4. deception defense as an important but not necessarily first-maximized method

## 5. Role Mapping Guidance

At this stage:

- avoid equating existing implementation modules directly with top-level product methods
- evaluate modules only in terms of how they support a method family
- keep the governance object and lifecycle above any individual technical system
