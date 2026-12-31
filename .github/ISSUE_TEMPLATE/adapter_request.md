<!-- Adapter Request -->
name: Adapter Request
description: Request support for a new application (Figma, Blender, PowerPoint, etc.)
title: "[ADAPTER] "
labels: ["adapter", "triage"]
body:
  - type: markdown
    attributes:
      value: "## Adapter Request\n\nWant Mold to support your favorite app? Request an adapter here."
  - type: input
    id: app_name
    attributes:
      label: Application Name
      description: e.g. Figma, Blender, Microsoft PowerPoint, Adobe Photoshop
      placeholder: "Figma"
    validations:
      required: true
  - type: input
    id: app_version
    attributes:
      label: Application Version
      description: Which version do you use?
      placeholder: "latest"
    validations:
      required: true
  - type: textarea
    id: use_case
    attributes:
      label: Use Case
      description: What would you do with Mold + this app? (e.g. "auto-layout frames via AI agent")
    validations:
      required: true
  - type: checkboxes
    id: capabilities
    attributes:
      label: Needed Capabilities
      options:
        - label: Read (inspect object tree)
        - label: Write (modify properties)
        - label: Invoke (click buttons, run commands)
      required: true
  - type: input
    id: volunteer
    attributes:
      label: Can you build this adapter?
      description: If yes, leave your GitHub username
      placeholder: "@username"
