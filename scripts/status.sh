#!/usr/bin/env bash
set -euo pipefail

state_file="docs/teacher/PROJECT_STATE.md"

printf '%s\n' "RB65 project state"
printf '%s\n' "=================="
sed -n '/^## Active slice$/,/^## /p' "$state_file" | sed '$d'
printf '\n'
sed -n '/^## Exact next action$/,/^## /p' "$state_file" | sed '$d'
