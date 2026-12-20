---
"slipway-mcp": minor
---

Convert `slipway_build` to MCP Tasks (SEP-2663): when the client negotiates the `io.modelcontextprotocol/tasks` extension, the build runs as a task — an immediate handle, progress read back through `tasks/get`, and mid-run `tasks/cancel` that stops the running build and lands a cancelled receipt. Unnegotiated calls keep the synchronous shape, and build preflight stays synchronous either way. Trial verdict ADOPT (real-workload comparison in trial run 3; the successful-build AAB parity leg still awaits the pinned NDK 30 on primo).
