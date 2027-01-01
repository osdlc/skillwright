---
description: Reviews a diff.
allowed-tools: [Read, Grep]
arguments:
  - name: pr
    description: The pull request.
    required: true
  - name: depth
    values: [quick, thorough]
    default: quick
claude:
  model: opus
---

Run /[[lint]], then /[[extra:notes]]. Follow [[tone#Tone|our tone]] and
[the steps](references/steps.md#first). See [[signing]].

![[diagram.png]]

![[sample.sh]]

A `<name>` outside a link stays as it is.
