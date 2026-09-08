# 22 · Internal environment variables

Operator-facing environment variables read by the agent. Feature toggles accept
`1`/`0` or `true`/`false` (case-insensitive) and are mirrored in `25-enterprise.md`.

| Variable | Feature key | Config path | Compiled default |
|---|---|---|---|---|
| `GROK_SESSION_SEARCH` | `session_search` | `features.session_search` | true |
| `GROK_LSP_TOOLS` | `lsp_tools` | `features.lsp_tools` | false |
| `GROK_WEB_FETCH` | `web_fetch` | `features.web_fetch` | false |
| `GROK_SESSION_RECAP` | `session_recap` | `features.session_recap` | true |
| `GROK_ASK_USER_QUESTION` | `ask_user_question` | `features.ask_user_question` | true |
| `GROK_VOICE_MODE` | `voice_mode` | `features.voice_mode` | true |
| `GROK_WRITE_FILE` | `write_file` | `features.write_file` | true |
| `GROK_FEEDBACK_ENABLED` | `feedback` | `features.feedback` | true |
| `GROK_FEEDBACK_TRACE_CARD` | `feedback_trace_card` | `features.feedback_trace_card` | false |
| `GROK_TURN_SUMMARY` | `turn_summary` | `features.turn_summary` | true |
| `GROK_CANCEL_REWIND` | `cancel_rewind` | `features.cancel_rewind` | true |
| `GROK_COMPACTION_VERBATIM_INPUT` | `compaction_verbatim_input` | `features.compaction_verbatim_input` | true |
| `GROK_TWO_PASS_COMPACTION` | `two_pass_compaction` | `features.two_pass_compaction` | true |
| `GROK_BACKEND_SEARCH` | `backend_tools` | `features.backend_tools` | true |
| `GROK_AUTO_WAKE` | `auto_wake` | `features.auto_wake` | true |
| `GROK_SUBAGENT_WORKTREE_SNAPSHOT` | `subagent_worktree_snapshot` | `features.subagent_worktree_snapshot` | false |
| `GROK_ACTIVE_AGENT_MESSAGES` | `active_agent_messages` | `features.active_agent_messages` | false |
