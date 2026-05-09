## Context

The OSS entrypoint currently initializes `ChannelState` with production Warp and Oz configuration, including `https://app.warp.dev`, RTC/session-sharing URLs, Firebase auth, and `https://oz.warp.dev`. Those service roots feed app auth, REST/GraphQL clients, cloud objects, settings sync, Warp Drive cloud behavior, AI/Oz/cloud agent flows, billing, team management, telemetry-adjacent UX, and several service-linked settings pages.

The target is a macOS-only personal build. It keeps local terminal and local CLI-agent workflows but removes all app-owned connections to Warp official services. Third-party CLI agents may still perform their own network access outside Warp's service layer.

## Goals / Non-Goals

**Goals:**

- Make the macOS personal build start and run without Warp official service configuration.
- Remove Oz, cloud agent, ambient agent, login, cloud sync/share, billing, team, telemetry, crash reporting, and autoupdate surfaces from the personal build.
- Preserve local terminal, pane/tab/workspace, local settings, ordinary SSH, local MCP stdio/config, and local CLI-agent harnesses.
- Use compile errors and focused tests to drive code deletion after service entrypoints are cut.

**Non-Goals:**

- Maintaining Linux or Windows builds during this change.
- Providing a replacement self-hosted Warp server, GraphQL API, Firebase auth, or Oz service.
- Preserving cloud history, shared Warp Drive objects, team settings, billing state, or cloud agent runs.
- Preventing user-installed local CLI agents from contacting their own third-party providers.

## Decisions

0. **Use the superpowers route as an implementation gate.**
   - Rationale: This change is broad enough that the implementation must follow the superpowers sequence: `using-superpowers` → `brainstorming` review → `writing-plans` implementation plan → either `subagent-driven-development` or `executing-plans` → `verification-before-completion`.
   - Alternative considered: Use only the OpenSpec task list. That captures scope, but it does not provide the execution discipline, review gates, or verification guardrails required for a change of this size.

1. **Introduce a service-free personal configuration rather than repointing URLs.**
   - Rationale: Empty or absent service config makes accidental official-service calls easier to detect than replacing endpoints with dummy URLs.
   - Alternative considered: Point all URLs at localhost. That can hide unintended calls and requires placeholder servers.

2. **Cut service roots before deleting modules.**
   - Rationale: `ChannelState::server_root_url()`, `oz_root_url()`, Firebase config, RTC, and session sharing are central fan-out points. Cutting them first exposes real dependencies through compiler errors and disabled UI paths.
   - Alternative considered: Delete GraphQL/auth/Oz modules first. That risks breaking local agent code before the retained path is clearly isolated.

3. **Separate local agent harnesses from cloud/Oz agent code.**
   - Rationale: The retained feature is local command execution for CLI agents such as Codex, Claude Code, and Gemini. Cloud provider, workload token, artifact upload, task, ambient, and Oz dashboard code should not remain in that path.
   - Alternative considered: Remove all AI code. That conflicts with the requirement to keep local AI/Agent functionality.

4. **Keep local objects only when they do not require cloud semantics.**
   - Rationale: Local notebooks/workflows or local drive-like data can remain if they are file/local-database backed. Sharing, permissions, cloud object subscriptions, and sync are removed.
   - Alternative considered: Remove all notebook/workflow code. That is simpler but may unnecessarily remove personal-use local workflows.

5. **Remove official OAuth dependencies for MCP.**
   - Rationale: Static official OAuth provider config depends on Warp-managed credentials/callbacks. Personal build keeps local MCP configuration and stdio transports.
   - Alternative considered: Support user-supplied OAuth clients immediately. That can be added later but is not required to remove Warp official dependencies.

## Risks / Trade-offs

- Local and cloud agent code may be tightly coupled → Mitigate by first identifying local harness entrypoints and adding compile-time boundaries before deleting cloud paths.
- Generated GraphQL types may be referenced broadly → Mitigate by removing usage incrementally, then removing the crate only when unused.
- UI may contain many service-linked entrypoints → Mitigate by removing route/menu/action registration before deleting view models.
- Settings previously synced to cloud may have local fallbacks with changed semantics → Mitigate by documenting local-only persistence and adding focused tests around settings initialization.
- macOS-only scope may leave other targets broken → Mitigate by making the proposal explicit and avoiding claims about Linux/Windows support.

## Migration Plan

0. Run the superpowers planning route before touching application code:
   - Re-check applicable skills with `superpowers:using-superpowers`.
   - Treat the existing exploration as brainstorming context and perform a focused self-review for missing assumptions, contradictions, and overbroad scope.
   - Use `superpowers:writing-plans` to create a detailed implementation plan before code changes.
   - Choose `superpowers:subagent-driven-development` or `superpowers:executing-plans` for implementation.
   - Use `superpowers:verification-before-completion` before reporting completion.
1. Add or convert the macOS OSS entrypoint to a personal service-free configuration.
2. Remove service-linked UI/actions and startup registrations for login, Oz/cloud agents, teams, billing, cloud environments, cloud runs, cloud sync/share, telemetry, crash reporting, and autoupdate.
3. Isolate local CLI-agent harnesses from cloud/Oz APIs.
4. Convert retained settings/object behavior to local-only storage.
5. Remove now-unreferenced auth, server API, GraphQL, cloud object, Oz/cloud agent, telemetry, and official OAuth code.
6. Verify with macOS build, formatting, clippy where practical, and focused tests for local settings and local agent startup.
