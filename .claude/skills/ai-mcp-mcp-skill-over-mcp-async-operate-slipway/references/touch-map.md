# Touch map — ai-mcp-mcp-skill-over-mcp-async-operate-slipway

What this skill touches across the estate, extracted from the
bundle's own text. Paths use $-variable form wherever a variable
form exists (path-variable convention, 2026-12-20) and are
machine-named (hatch / primo) where a concrete path remains.

mcp_servers:
  - slipway
mcp_tools:
  - slipway_bundle_check
  - slipway_build
  - slipway_certify
  - slipway_device_close
  - slipway_device_open
  - slipway_device_verify
  - slipway_drive_app
  - slipway_inspect
  - slipway_install
  - slipway_release
  - slipway_release_check
  - slipway_sign
  - slipway_status
  - slipway_toolchain
  - slipway_verify
binaries:
  - none named in the bundle text
paths_read:
  - none named in the bundle text
paths_written:
  - $HOME/.GH/Qompass/slipway (machine: hatch or primo (mirror trees exist on both))
processes_services:
  - none named in the bundle text
sibling_skills:
  - game-light-show-publish (SK-0389)
  - ontrack-release-publish (SK-0513)
  - release-fdroid-publish (SK-0515)
external_services:
  - none named in the bundle text

provenance:
  generated_from: bundle text (text-extracted)
  sources: SKILL.md
  date: 2026-12-20
  verification: pending batch spot-verification
