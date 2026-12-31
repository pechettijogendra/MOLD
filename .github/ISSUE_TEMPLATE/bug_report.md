<!-- Bug Report -->
name: Bug Report
description: File a bug report for Mold
title: "[BUG] "
labels: ["bug", "triage"]
body:
  - type: markdown
    attributes:
      value: "## Bug Report\n\nThanks for helping make Mold better!"
  - type: input
    id: version
    attributes:
      label: Mold Version
      description: What version of Mold are you running?
      placeholder: "0.1.0"
    validations:
      required: true
  - type: input
    id: os
    attributes:
      label: Operating System
      description: Windows / macOS / Linux
      placeholder: "Windows 11"
    validations:
      required: true
  - type: textarea
    id: description
    attributes:
      label: Description
      description: What happened? What did you expect to happen?
    validations:
      required: true
  - type: textarea
    id: steps
    attributes:
      label: Steps to Reproduce
      description: Minimal steps to reproduce the bug
      placeholder: |
        1. Run `mold list`
        2. Run `mold inspect demo`
        3. Observe error
    validations:
      required: true
  - type: textarea
    id: logs
    attributes:
      label: Logs / Error Output
      description: Paste any error messages or logs
      render: shell
  - type: checkboxes
    id: tests
    attributes:
      label: Tests
      options:
        - label: I ran `cargo test --all-targets` and tests pass
          required: true
