<!-- Feature Request -->
name: Feature Request
description: Suggest a new feature for Mold
title: "[FEATURE] "
labels: ["enhancement", "triage"]
body:
  - type: markdown
    attributes:
      value: "## Feature Request\n\nHave an idea for Mold? Tell us about it!"
  - type: textarea
    id: problem
    attributes:
      label: Problem
      description: What problem are you trying to solve?
    validations:
      required: true
  - type: textarea
    id: solution
    attributes:
      label: Proposed Solution
      description: How should Mold solve this?
    validations:
      required: true
  - type: textarea
    id: alternatives
    attributes:
      label: Alternatives
      description: Any alternative solutions you've considered?
  - type: dropdown
    id: category
    attributes:
      label: Category
      options:
        - Core engine
        - AI agent
        - Adapter (app support)
        - Plugin system
        - CLI
        - GUI workspace
        - Other
      default: "Core engine"
    validations:
      required: true
