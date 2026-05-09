## 0. Superpowers Route

- [ ] 0.1 Re-run `superpowers:using-superpowers` before implementation and list the skills that apply to the next phase.
- [ ] 0.2 Perform a focused `superpowers:brainstorming` self-review of the accepted scope: macOS-only, local terminal retained, local CLI agents retained, Warp/Oz official services removed.
- [ ] 0.3 Use `superpowers:writing-plans` to create a detailed implementation plan before touching application code.
- [ ] 0.4 Choose and follow either `superpowers:subagent-driven-development` or `superpowers:executing-plans` for code execution.
- [ ] 0.5 Use `superpowers:verification-before-completion` before claiming any task group or full implementation is complete.

## 1. Service Boundary

- [ ] 1.1 Add a macOS personal build configuration that does not initialize production Warp server, Firebase, RTC, session-sharing, Oz, telemetry, crash-reporting, or autoupdate settings.
- [ ] 1.2 Replace OSS startup usage of `WarpServerConfig::production()` and `OzConfig::production()` with the service-free personal configuration.
- [ ] 1.3 Make removed service endpoint access fail through explicit unavailable-capability paths instead of constructing `warp.dev` or Oz URLs.
- [ ] 1.4 Add focused checks or tests proving personal startup does not expose official Warp/Oz service roots.

## 2. Product Surface Removal

- [ ] 2.1 Remove or gate login, logout, account, Firebase auth, and reauth UI/actions from the personal macOS build.
- [ ] 2.2 Remove or gate teams, billing, usage, quota, referrals, invites, and workspace cloud management UI/actions.
- [ ] 2.3 Remove or gate Oz launch, cloud runs, cloud agents, ambient agents, cloud environments, workload-token, and agent-task UI/actions.
- [ ] 2.4 Remove or gate cloud sync, sharing, permissions, guest access, and live cloud update surfaces for retained local objects.
- [ ] 2.5 Remove or gate telemetry, crash-reporting, autoupdate, official release-channel, and official documentation/service-link entrypoints.

## 3. Local-Only Retained Features

- [ ] 3.1 Verify local terminal creation, pane/tab/workspace behavior, local file operations, themes, and local settings still work on macOS without login.
- [ ] 3.2 Preserve ordinary SSH terminal sessions while removing remote indexing and remote AI flows that require Warp services.
- [ ] 3.3 Isolate local CLI-agent harnesses for Codex, Claude Code, Gemini, and other local command agents from Oz/cloud/server APIs.
- [ ] 3.4 Preserve local MCP stdio/file configuration and remove official/static OAuth provider setup.
- [ ] 3.5 Convert retained notebooks/workflows/drive-like objects to local-only behavior or remove any object type that cannot operate without cloud semantics.

## 4. Code Deletion and Dependency Cleanup

- [ ] 4.1 Delete or stop compiling unreferenced auth, server API, GraphQL, cloud object, Oz/cloud agent, telemetry, crash-reporting, autoupdate, billing, team, referral, and official OAuth code.
- [ ] 4.2 Remove unused workspace dependencies and generated GraphQL artifacts after all app references are gone.
- [ ] 4.3 Clean up service-linked tests and add replacement tests for personal local startup, local settings persistence, local CLI-agent launch, and local MCP stdio configuration.
- [ ] 4.4 Update user-facing docs for the personal macOS build scope and explicitly note that third-party CLI agents may use their own provider network access.

## 5. Verification

- [ ] 5.1 Run formatting for touched Rust files.
- [ ] 5.2 Run the narrowest relevant unit tests for changed startup, settings, local agent, and MCP modules.
- [ ] 5.3 Run a macOS personal build check.
- [ ] 5.4 Search the retained personal build path for `warp.dev`, `oz.warp.dev`, Firebase, telemetry, Sentry, RudderStack, and autoupdate references and resolve any remaining app-owned official service dependency.
