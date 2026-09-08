# 25 · Enterprise feature pinning

Source of truth: `xai_grok_config_types::registry::FEATURES`. This table is the
operator mirror; the pager's `registered_features_are_documented` test keeps them
in sync. Enterprise pins (`managed_config.toml` / MDM requirements) win over the
user config and environment tiers. `Remote tier` marks features that also have a
server-side `RemoteSettings` value.

| Config key | Config path | Env override | Compiled default | Remote tier |
|---|---|---|---|---|---|
| `session_search` | `features.session_search` | `GROK_SESSION_SEARCH` | true | yes |
| `lsp_tools` | `features.lsp_tools` | `GROK_LSP_TOOLS` | false | yes |
| `web_fetch` | `features.web_fetch` | `GROK_WEB_FETCH` | false | yes |
| `session_recap` | `features.session_recap` | `GROK_SESSION_RECAP` | true | yes |
| `ask_user_question` | `features.ask_user_question` | `GROK_ASK_USER_QUESTION` | true | yes |
| `voice_mode` | `features.voice_mode` | `GROK_VOICE_MODE` | true | yes |
| `write_file` | `features.write_file` | `GROK_WRITE_FILE` | true | yes |
| `feedback` | `features.feedback` | `GROK_FEEDBACK_ENABLED` | true | yes |
| `feedback_trace_card` | `features.feedback_trace_card` | `GROK_FEEDBACK_TRACE_CARD` | false | yes |
| `turn_summary` | `features.turn_summary` | `GROK_TURN_SUMMARY` | true | yes |
| `cancel_rewind` | `features.cancel_rewind` | `GROK_CANCEL_REWIND` | true | yes |
| `compaction_verbatim_input` | `features.compaction_verbatim_input` | `GROK_COMPACTION_VERBATIM_INPUT` | true | yes |
| `two_pass_compaction` | `features.two_pass_compaction` | `GROK_TWO_PASS_COMPACTION` | true | yes |
| `backend_tools` | `features.backend_tools` | `GROK_BACKEND_SEARCH` | true | — |
| `auto_wake` | `features.auto_wake` | `GROK_AUTO_WAKE` | true | yes |
| `subagent_worktree_snapshot` | `features.subagent_worktree_snapshot` | `GROK_SUBAGENT_WORKTREE_SNAPSHOT` | false | yes |
| `active_agent_messages` | `features.active_agent_messages` | `GROK_ACTIVE_AGENT_MESSAGES` | false | yes |
