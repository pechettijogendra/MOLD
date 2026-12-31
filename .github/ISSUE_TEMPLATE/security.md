<!-- Security Report -->
name: Security Report
description: Report a security vulnerability
title: "[SECURITY] "
labels: ["security", "triage"]
body:
  - type: markdown
    attributes:
      value: "## Security Report\n\n**Please do not open public issues for security vulnerabilities.**\n\nEmail maintainers@mold.run directly with details. If you must use this template, the issue will be created as private."
  - type: textarea
    id: vulnerability
    attributes:
      label: Vulnerability Details
      description: Describe the security issue and potential impact
    validations:
      required: true
  - type: textarea
    id: reproduction
    attributes:
      label: Reproduction Steps
      description: Steps to reproduce the vulnerability
    validations:
      required: true
  - type: input
    id: contact
    attributes:
      label: Contact Email
      description: How can we reach you?
    validations:
      required: true
